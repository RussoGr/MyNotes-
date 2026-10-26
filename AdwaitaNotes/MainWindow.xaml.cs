using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Data;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Documents;
using System.Windows.Threading;
using AdwaitaNotes.Models;
using AdwaitaNotes.Services;
using Microsoft.Win32;

namespace AdwaitaNotes;

public partial class MainWindow : Window
{
    // Margen que se agrega al maximizar (una ventana sin borde se pasa unos píxeles de la pantalla).
    private const double MaxInset = 8;

    // Colores de sintaxis: 1 comentario, 2 texto, 3 número, 4 palabra clave, 5 variable, 6 función.
    private static readonly Regex Tok = new Regex(
        @"((?<!:)//.*|/\*[\s\S]*?\*/|#(?=[ \t!]|$).*)" +
        @"|(""(?:\\.|[^""\\\n])*""|(?<![A-Za-z0-9À-ÿ])'(?:\\.|[^'\\\n])*'(?![A-Za-z0-9À-ÿ])|`(?:\\.|[^`\\])*`)" +
        @"|(\b\d+(?:\.\d+)?\b)" +
        @"|((?<![\wÀ-ÿ$])(?:function|const|let|var|return|if|else|elif|for|while|switch|case|break|continue|class|import|export|try|catch|except|finally|throw|raise|async|await|def|lambda|None|True|False|null|undefined|true|false|this|new|self|print|echo|sudo|npm|pip|git|chmod|mkdir|fi|then|done|esac|yield|typeof|console|require)(?![\wÀ-ÿ]))" +
        @"|(\$[A-Za-z_]\w*)" +
        @"|([A-Za-z_]\w*(?=\())",
        RegexOptions.Multiline | RegexOptions.Compiled);

    private readonly Store _store = new Store();
    private readonly Data _data;
    private readonly Prefs _prefs;

    private readonly ObservableCollection<Note> _tabs = new ObservableCollection<Note>();
    private readonly ObservableCollection<Note> _library = new ObservableCollection<Note>();
    private readonly ObservableCollection<Note> _trash = new ObservableCollection<Note>();
    private readonly ICollectionView _libView;

    private Note _current;
    private bool _ready, _loading, _forceClose, _closingFlow;
    private bool _trashMode, _emptyArmed;
    private string _search = "";

    private TaskCompletionSource<string> _dlg;
    private string _dlgCancel = "cancel";

    private readonly DispatcherTimer _toastTimer;
    private readonly DispatcherTimer _prefTimer;

    private readonly List<int> _matches = new List<int>();
    private int _matchIdx = -1;

    public MainWindow()
    {
        InitializeComponent();

        _data = _store.Load();
        _prefs = _data.Prefs;
        _prefs.Transp = Math.Clamp(_prefs.Transp, 0.55, 1.0);

        long cutoff = Now() - 30L * 24 * 3600 * 1000;
        foreach (var d in _data.Notes.OrderByDescending(x => x.Updated))
            _library.Add(Note.FromDto(d));
        foreach (var d in _data.Trash.Where(t => t.DeletedAt == 0 || t.DeletedAt >= cutoff))
            _trash.Add(Note.FromDto(d));

        NotesList.ItemsSource = _library;
        TrashList.ItemsSource = _trash;
        TabList.ItemsSource = _tabs;

        _libView = CollectionViewSource.GetDefaultView(_library);
        _libView.Filter = FilterNote;
        _library.CollectionChanged += (_, _) => RefreshSidebar();
        _trash.CollectionChanged += (_, _) => RefreshSidebar();

        _toastTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(2) };
        _toastTimer.Tick += (_, _) => { _toastTimer.Stop(); ToastBox.Visibility = Visibility.Collapsed; };
        _prefTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(400) };
        _prefTimer.Tick += (_, _) => { _prefTimer.Stop(); Persist(); };

        ThemeAuto.IsChecked = _prefs.Theme == "auto" || (_prefs.Theme != "light" && _prefs.Theme != "dark");
        ThemeLight.IsChecked = _prefs.Theme == "light";
        ThemeDark.IsChecked = _prefs.Theme == "dark";
        NarrowSwitch.IsChecked = _prefs.Narrow;
        MonoSwitch.IsChecked = _prefs.Mono;
        TranspSlider.Value = 1.0 - _prefs.Transp;
        UpdateTranspLabel();

        ApplyTheme();
        ApplyFont();
        ApplyNarrow();

        _ready = true;
        RefreshSidebar();
        NewTab();
        Persist();
    }

    private static long Now() => DateTimeOffset.UtcNow.ToUnixTimeMilliseconds();

    private void Persist()
    {
        _data.Notes = _library.Select(n => n.ToDto()).ToList();
        _data.Trash = _trash.Select(n => n.ToDto()).ToList();
        _data.Prefs = _prefs;
        _store.Save(_data);
    }

    // ================= Tema, fuente y transparencia =================

    private static bool SystemIsDark()
    {
        try
        {
            using var key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
            return key?.GetValue("AppsUseLightTheme") is int v && v == 0;
        }
        catch { return false; }
    }

    private void ApplyTheme()
    {
        bool dark = _prefs.Theme == "dark" || (_prefs.Theme != "light" && SystemIsDark());
        var dict = new ResourceDictionary
        {
            Source = new Uri(dark ? "pack://application:,,,/Themes/Dark.xaml" : "pack://application:,,,/Themes/Light.xaml")
        };
        Application.Current.Resources.MergedDictionaries[0] = dict;
        ApplyGlass();
        if (_ready) Highlight();
    }

    private void ApplyGlass()
    {
        var c = (Color)Application.Current.Resources["ViewColor"];
        byte a = (byte)Math.Round(255 * _prefs.Transp);
        Application.Current.Resources["WindowBg"] = new SolidColorBrush(Color.FromArgb(a, c.R, c.G, c.B));
        Application.Current.Resources["TabFill"] = new SolidColorBrush(Color.FromArgb(a, c.R, c.G, c.B));
    }

    private void ApplyFont()
    {
        var f = _prefs.Mono ? new FontFamily("Cascadia Mono, Consolas") : new FontFamily("Segoe UI Variable Text, Segoe UI");
        Editor.FontFamily = f;
        Underlay.FontFamily = f;
    }

    private void ApplyNarrow()
    {
        EditorGrid.MaxWidth = _prefs.Narrow ? 760 : double.PositiveInfinity;
        EditorGrid.HorizontalAlignment = _prefs.Narrow ? HorizontalAlignment.Center : HorizontalAlignment.Stretch;
    }

    private void UpdateTranspLabel()
    {
        TranspLabel.Text = ((int)Math.Round((1.0 - _prefs.Transp) * 100)) + " %";
    }

    private void Theme_Click(object sender, RoutedEventArgs e)
    {
        _prefs.Theme = (string)((RadioButton)sender).Tag;
        ApplyTheme();
        Persist();
    }

    private void Narrow_Click(object sender, RoutedEventArgs e)
    {
        _prefs.Narrow = NarrowSwitch.IsChecked == true;
        ApplyNarrow();
        Persist();
    }

    private void Mono_Click(object sender, RoutedEventArgs e)
    {
        _prefs.Mono = MonoSwitch.IsChecked == true;
        ApplyFont();
        Persist();
    }

    private void Transp_ValueChanged(object sender, RoutedPropertyChangedEventArgs<double> e)
    {
        if (!_ready) return;
        _prefs.Transp = 1.0 - e.NewValue;
        UpdateTranspLabel();
        ApplyGlass();
        _prefTimer.Stop();
        _prefTimer.Start();
    }

    // ================= Ventana =================

    private void TitleBar_MouseDown(object sender, MouseButtonEventArgs e)
    {
        if (e.ClickCount == 2) { ToggleMaximize(); return; }
        if (e.LeftButton == MouseButtonState.Pressed)
        {
            try { DragMove(); } catch { }
        }
    }

    private void ToggleMaximize()
    {
        WindowState = WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized;
    }

    private void Window_StateChanged(object sender, EventArgs e)
    {
        bool max = WindowState == WindowState.Maximized;
        Root.Margin = new Thickness(max ? MaxInset : 0);
        Root.CornerRadius = new CornerRadius(max ? 0 : 12);
        MaxBtn.Content = max ? "" : "";
    }

    private void Minimize_Click(object sender, RoutedEventArgs e) => WindowState = WindowState.Minimized;
    private void Maximize_Click(object sender, RoutedEventArgs e) => ToggleMaximize();
    private void Close_Click(object sender, RoutedEventArgs e) => Close();

    private void SaveWrap_MouseEnter(object sender, MouseEventArgs e) => SaveAsBtn.Visibility = Visibility.Visible;
    private void SaveWrap_MouseLeave(object sender, MouseEventArgs e) => SaveAsBtn.Visibility = Visibility.Collapsed;

    private async void Window_Closing(object sender, CancelEventArgs e)
    {
        if (_forceClose) return;
        e.Cancel = true;
        await CloseAllAsync();
    }

    private async Task CloseAllAsync()
    {
        if (_closingFlow) return;
        _closingFlow = true;
        foreach (var n in _tabs.ToList())
        {
            bool empty = n.Fresh && string.IsNullOrWhiteSpace(n.Text);
            if (empty || !n.Dirty) continue;
            TabList.SelectedItem = n;
            var r = await AskSaveAsync(n);
            if (r == "cancel" || (r == "save" && !SaveNote(n)))
            {
                _closingFlow = false;
                return;
            }
        }
        Persist();
        _forceClose = true;
        Close();
    }

    // ================= Teclado y arrastrar archivos =================

    private void Window_PreviewKeyDown(object sender, KeyEventArgs e)
    {
        if (_dlg != null)
        {
            if (e.Key == Key.Escape) { CloseDialog(_dlgCancel); e.Handled = true; }
            return;
        }

        if (e.Key == Key.Escape && FindBar.Visibility == Visibility.Visible)
        {
            CloseFind();
            e.Handled = true;
            return;
        }

        bool ctrl = (Keyboard.Modifiers & ModifierKeys.Control) != 0;
        bool shift = (Keyboard.Modifiers & ModifierKeys.Shift) != 0;
        if (!ctrl) return;

        switch (e.Key)
        {
            case Key.N: NewTab(); break;
            case Key.W: _ = CloseTabAsync(_current); break;
            case Key.S: SaveNote(_current, shift); break;
            case Key.O: OpenFileDialogAndLoad(); break;
            case Key.F: OpenFind(); break;
            case Key.B: SetSidebar(Sidebar.Visibility != Visibility.Visible); break;
            case Key.D: DeleteActive(); break;
            case Key.Tab: CycleTab(shift ? -1 : 1); break;
            default: return;
        }
        e.Handled = true;
    }

    private void Window_PreviewDragOver(object sender, DragEventArgs e)
    {
        if (e.Data.GetDataPresent(DataFormats.FileDrop))
        {
            e.Effects = DragDropEffects.Copy;
            e.Handled = true;
        }
    }

    private void Window_PreviewDrop(object sender, DragEventArgs e)
    {
        if (e.Data.GetData(DataFormats.FileDrop) is string[] files)
        {
            foreach (var f in files) OpenFile(f);
            e.Handled = true;
        }
    }

    private void CycleTab(int dir)
    {
        if (_tabs.Count < 2 || _current == null) return;
        int i = (_tabs.IndexOf(_current) + dir + _tabs.Count) % _tabs.Count;
        TabList.SelectedItem = _tabs[i];
    }

    // ================= Pestañas =================

    private Note NewTab()
    {
        var n = new Note { Updated = Now() };
        _tabs.Add(n);
        TabList.SelectedItem = n;
        ScrollTabsToEnd();
        return n;
    }

    private void ScrollTabsToEnd()
    {
        Dispatcher.BeginInvoke(new Action(() => TabScroller.ScrollToRightEnd()), DispatcherPriority.Loaded);
    }

    private void NewTab_Click(object sender, RoutedEventArgs e) => NewTab();

    private void TabList_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (!_ready) return;
        if (_current != null) _current.Caret = Editor.CaretIndex;
        _current = TabList.SelectedItem as Note;
        LoadCurrent();
        SyncListSelection();
    }

    private void LoadCurrent()
    {
        _loading = true;
        Editor.IsUndoEnabled = false;
        Editor.Text = _current?.Text ?? "";
        Editor.IsUndoEnabled = true;
        _loading = false;

        int caret = _current == null ? 0 : Math.Min(_current.Caret, Editor.Text.Length);
        Editor.CaretIndex = caret;
        Highlight();
        UpdateStats();
        if (FindBar.Visibility == Visibility.Visible) RunFind(false);

        Dispatcher.BeginInvoke(new Action(() =>
        {
            if (_dlg != null) return;
            if (_current != null && _current.IsRenaming) return;
            if (FindBar.Visibility == Visibility.Visible && FindBox.IsKeyboardFocusWithin) return;
            Editor.Focus();
        }), DispatcherPriority.Input);
    }

    private void SyncListSelection()
    {
        if (!_ready) return;
        NotesList.SelectedItem = (_current != null && _library.Contains(_current)) ? _current : null;
    }

    private void Tab_MouseDown(object sender, MouseButtonEventArgs e)
    {
        if (e.ClickCount == 2 && ((FrameworkElement)sender).DataContext is Note n)
        {
            n.IsRenaming = true;
            e.Handled = true;
        }
    }

    private void TabClose_Click(object sender, RoutedEventArgs e)
    {
        if (((FrameworkElement)sender).DataContext is Note n) _ = CloseTabAsync(n);
    }

    private void TabScroller_PreviewMouseWheel(object sender, MouseWheelEventArgs e)
    {
        TabScroller.ScrollToHorizontalOffset(TabScroller.HorizontalOffset - e.Delta);
        e.Handled = true;
    }

    private async Task CloseTabAsync(Note n)
    {
        if (n == null) return;
        bool empty = n.Fresh && string.IsNullOrWhiteSpace(n.Text);
        if (!empty && n.Dirty)
        {
            var r = await AskSaveAsync(n);
            if (r == "cancel") return;
            if (r == "save" && !SaveNote(n)) return;
        }
        // Si no se guardó, la nota (si ya existía) queda en la barra lateral con su último texto guardado.
        if (!n.Fresh && n.Dirty) n.Text = n.SavedText;
        RemoveTab(n);
    }

    private Task<string> AskSaveAsync(Note n)
    {
        return AskAsync(
            "¿Guardar los cambios?",
            "«" + n.Title + "» tiene cambios sin guardar.",
            "cancel",
            ("save", "Guardar", "PrimaryButton"),
            ("discard", "No guardar", "FlatButton"),
            ("cancel", "Cancelar", "FlatButton"));
    }

    private void RemoveTab(Note n)
    {
        int idx = _tabs.IndexOf(n);
        if (idx < 0) return;
        _tabs.Remove(n);
        if (_tabs.Count == 0)
        {
            NewTab();
        }
        else if (TabList.SelectedItem == null)
        {
            TabList.SelectedItem = _tabs[Math.Min(idx, _tabs.Count - 1)];
        }
    }

    // Renombrar con doble clic
    private void RenameBox_IsVisibleChanged(object sender, DependencyPropertyChangedEventArgs e)
    {
        var tb = (TextBox)sender;
        if (tb.IsVisible && tb.DataContext is Note n)
        {
            tb.Text = n.Title;
            tb.Dispatcher.BeginInvoke(new Action(() => { tb.Focus(); tb.SelectAll(); }), DispatcherPriority.Input);
        }
    }

    private void RenameBox_KeyDown(object sender, KeyEventArgs e)
    {
        var tb = (TextBox)sender;
        if (e.Key == Key.Enter) { CommitRename(tb, true, true); e.Handled = true; }
        else if (e.Key == Key.Escape) { CommitRename(tb, false, true); e.Handled = true; }
    }

    private void RenameBox_LostFocus(object sender, RoutedEventArgs e) => CommitRename((TextBox)sender, true, false);

    private void CommitRename(TextBox tb, bool save, bool focusEditor)
    {
        if (!(tb.DataContext is Note n) || !n.IsRenaming) return;
        n.IsRenaming = false;
        if (save)
        {
            var t = tb.Text.Trim();
            if (t.Length > 0 && t != n.Title)
            {
                n.Title = t;
                if (_library.Contains(n)) Persist();
            }
        }
        if (focusEditor) Editor.Focus();
    }

    // ================= Editor =================

    private void Editor_TextChanged(object sender, TextChangedEventArgs e)
    {
        if (!_ready || _loading || _current == null) return;
        _current.Text = Editor.Text;
        Highlight();
        UpdateStats();
        if (FindBar.Visibility == Visibility.Visible) RunFind(false);
    }

    private void Editor_SelectionChanged(object sender, RoutedEventArgs e)
    {
        if (_ready) UpdatePos();
    }

    private void Editor_PreviewMouseWheel(object sender, MouseWheelEventArgs e)
    {
        Scroller.ScrollToVerticalOffset(Scroller.VerticalOffset - e.Delta * 0.6);
        e.Handled = true;
    }

    private void Scroller_SizeChanged(object sender, SizeChangedEventArgs e)
    {
        EditorGrid.MinHeight = Math.Max(0, Scroller.ActualHeight - 82);
    }

    private void Scroller_MouseDown(object sender, MouseButtonEventArgs e)
    {
        // Un clic en el espacio vacío debajo del texto lleva el cursor al final.
        if (!(e.OriginalSource is DependencyObject src)) return;
        if (IsInside(src, Editor) || HasAncestor<ScrollBar>(src)) return;
        Editor.Focus();
        Editor.CaretIndex = Editor.Text.Length;
    }

    private static bool IsInside(DependencyObject d, DependencyObject target)
    {
        while (d != null)
        {
            if (ReferenceEquals(d, target)) return true;
            d = d is Visual ? VisualTreeHelper.GetParent(d) : LogicalTreeHelper.GetParent(d);
        }
        return false;
    }

    private static bool HasAncestor<T>(DependencyObject d) where T : DependencyObject
    {
        while (d != null)
        {
            if (d is T) return true;
            d = d is Visual ? VisualTreeHelper.GetParent(d) : LogicalTreeHelper.GetParent(d);
        }
        return false;
    }

    private Brush Res(string key) => (Brush)FindResource(key);

    private void Highlight()
    {
        string text = Editor.Text ?? "";
        Underlay.Inlines.Clear();
        if (text.Length > 200_000)
        {
            Underlay.Inlines.Add(new Run(text));
            return;
        }

        Brush kw = Res("SynKw"), str = Res("SynStr"), com = Res("SynCom"),
              num = Res("SynNum"), fn = Res("SynFn"), vr = Res("SynVar");

        int last = 0;
        foreach (Match m in Tok.Matches(text))
        {
            if (m.Length == 0) continue;
            if (m.Index > last) Underlay.Inlines.Add(new Run(text.Substring(last, m.Index - last)));
            Brush b =
                m.Groups[1].Success ? com :
                m.Groups[2].Success ? str :
                m.Groups[3].Success ? num :
                m.Groups[4].Success ? kw :
                m.Groups[5].Success ? vr : fn;
            Underlay.Inlines.Add(new Run(m.Value) { Foreground = b });
            last = m.Index + m.Length;
        }
        if (last < text.Length) Underlay.Inlines.Add(new Run(text.Substring(last)));
    }

    private void UpdateStats()
    {
        string t = Editor.Text ?? "";
        int lines = 1, words = 0;
        bool inWord = false;
        foreach (char c in t)
        {
            if (c == '\n') lines++;
            if (char.IsWhiteSpace(c)) inWord = false;
            else if (!inWord) { inWord = true; words++; }
        }
        StatsText.Text = lines + (lines == 1 ? " línea" : " líneas") + "  ·  " +
                         words + (words == 1 ? " palabra" : " palabras") + "  ·  " +
                         t.Length + (t.Length == 1 ? " carácter" : " caracteres");
        UpdatePos();
    }

    private void UpdatePos()
    {
        string t = Editor.Text ?? "";
        int ci = Math.Min(Editor.CaretIndex, t.Length);
        int line = 1, lastNl = -1;
        for (int i = 0; i < ci; i++)
        {
            if (t[i] == '\n') { line++; lastNl = i; }
        }
        PosText.Text = "Lín " + line + ", Col " + (ci - lastNl);
    }

    // ================= Buscar =================

    private void Find_Click(object sender, RoutedEventArgs e)
    {
        if (FindBar.Visibility == Visibility.Visible) CloseFind(); else OpenFind();
    }

    private void OpenFind()
    {
        FindBar.Visibility = Visibility.Visible;
        var sel = Editor.SelectedText;
        if (!string.IsNullOrEmpty(sel) && !sel.Contains('\n')) FindBox.Text = sel;
        FindBox.Focus();
        FindBox.SelectAll();
        RunFind(false);
    }

    private void CloseFind()
    {
        FindBar.Visibility = Visibility.Collapsed;
        Editor.Focus();
    }

    private void FindClose_Click(object sender, RoutedEventArgs e) => CloseFind();

    private void FindBox_TextChanged(object sender, TextChangedEventArgs e)
    {
        if (_ready) RunFind(true);
    }

    private void FindBox_KeyDown(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Enter)
        {
            StepFind((Keyboard.Modifiers & ModifierKeys.Shift) != 0 ? -1 : 1);
            e.Handled = true;
        }
    }

    private void FindNext_Click(object sender, RoutedEventArgs e) => StepFind(1);
    private void FindPrev_Click(object sender, RoutedEventArgs e) => StepFind(-1);

    private void RunFind(bool jump)
    {
        _matches.Clear();
        _matchIdx = -1;
        string q = FindBox.Text ?? "";
        string t = Editor.Text ?? "";
        if (q.Length > 0)
        {
            int i = 0;
            while ((i = t.IndexOf(q, i, StringComparison.CurrentCultureIgnoreCase)) >= 0)
            {
                _matches.Add(i);
                i += Math.Max(1, q.Length);
            }
        }
        if (_matches.Count > 0)
        {
            int from = Editor.SelectionStart;
            _matchIdx = _matches.FindIndex(m => m >= from);
            if (_matchIdx < 0) _matchIdx = 0;
        }
        UpdateFindLabel();
        if (jump) GoToMatch();
    }

    private void StepFind(int dir)
    {
        if (_matches.Count == 0) return;
        _matchIdx = (_matchIdx + dir + _matches.Count) % _matches.Count;
        GoToMatch();
    }

    private void UpdateFindLabel()
    {
        if ((FindBox.Text ?? "").Length == 0) FindCount.Text = "";
        else if (_matches.Count == 0) FindCount.Text = "Sin resultados";
        else FindCount.Text = (_matchIdx + 1) + " de " + _matches.Count;
    }

    private void GoToMatch()
    {
        if (_matchIdx < 0 || _matchIdx >= _matches.Count) return;
        int pos = _matches[_matchIdx];
        Editor.Select(pos, FindBox.Text.Length);
        UpdateFindLabel();
        try
        {
            var r = Editor.GetRectFromCharacterIndex(pos);
            if (!r.IsEmpty)
            {
                double y = r.Top + EditorGrid.Margin.Top;
                Scroller.ScrollToVerticalOffset(Math.Max(0, y - Scroller.ViewportHeight / 3));
            }
        }
        catch { }
    }

    // ================= Guardar y abrir =================

    private static string SafeName(string s)
    {
        foreach (var c in Path.GetInvalidFileNameChars()) s = s.Replace(c, '_');
        s = s.Trim();
        return s.Length == 0 ? "Sin título" : s;
    }

    private bool SaveNote(Note n, bool saveAs = false)
    {
        if (n == null) return false;
        if (n.Fresh && string.IsNullOrWhiteSpace(n.Text) && !saveAs)
        {
            Toast("La nota está vacía");
            return false;
        }

        if (saveAs)
        {
            var dlg = new SaveFileDialog
            {
                Filter = "Texto (*.txt)|*.txt|Todos los archivos (*.*)|*.*",
                FileName = SafeName(n.Title) + ".txt",
                AddExtension = true,
                DefaultExt = ".txt",
            };
            if (!string.IsNullOrEmpty(n.FilePath))
            {
                try { dlg.InitialDirectory = Path.GetDirectoryName(n.FilePath); } catch { }
            }
            if (dlg.ShowDialog(this) != true) return false;
            n.FilePath = dlg.FileName;
            n.Title = Path.GetFileNameWithoutExtension(dlg.FileName);
        }

        if (!string.IsNullOrEmpty(n.FilePath))
        {
            try { File.WriteAllText(n.FilePath, n.Text, new UTF8Encoding(false)); }
            catch (Exception ex)
            {
                Toast("No se pudo guardar el archivo: " + ex.Message);
                return false;
            }
        }

        n.SavedText = n.Text;
        n.Fresh = false;
        n.Updated = Now();

        int i = _library.IndexOf(n);
        if (i < 0) _library.Insert(0, n);
        else if (i > 0) _library.Move(i, 0);

        Persist();
        SyncListSelection();
        Toast(saveAs ? "Guardado como " + n.Title : "Guardado");
        return true;
    }

    private void Save_Click(object sender, RoutedEventArgs e) => SaveNote(_current);
    private void SaveAs_Click(object sender, RoutedEventArgs e) => SaveNote(_current, true);
    private void Open_Click(object sender, RoutedEventArgs e) => OpenFileDialogAndLoad();

    private void OpenFileDialogAndLoad()
    {
        var dlg = new OpenFileDialog
        {
            Multiselect = true,
            Filter = "Texto y código|*.txt;*.md;*.js;*.ts;*.py;*.sh;*.json;*.html;*.css;*.cs;*.xml;*.csv;*.log;*.ini;*.yml;*.yaml|Todos los archivos (*.*)|*.*",
        };
        if (dlg.ShowDialog(this) == true)
        {
            foreach (var f in dlg.FileNames) OpenFile(f);
        }
    }

    private void OpenFile(string path)
    {
        try
        {
            var existing = _tabs.Concat(_library).FirstOrDefault(x =>
                !string.IsNullOrEmpty(x.FilePath) &&
                string.Equals(x.FilePath, path, StringComparison.OrdinalIgnoreCase));
            if (existing != null) { OpenNote(existing); return; }

            if (new FileInfo(path).Length > 8_000_000)
            {
                Toast("El archivo es demasiado grande");
                return;
            }

            string text = File.ReadAllText(path);
            var n = new Note
            {
                Title = Path.GetFileNameWithoutExtension(path),
                Text = text,
                SavedText = text,
                Fresh = false,
                FilePath = path,
                Updated = Now(),
            };
            _library.Insert(0, n);
            Persist();
            OpenNote(n);
        }
        catch (Exception ex)
        {
            Toast("No se pudo abrir: " + ex.Message);
        }
    }

    private void OpenNote(Note n)
    {
        Note blank = (_tabs.Count == 1 && _tabs[0].Fresh && string.IsNullOrEmpty(_tabs[0].Text)) ? _tabs[0] : null;
        if (!_tabs.Contains(n)) _tabs.Add(n);
        TabList.SelectedItem = n;
        if (blank != null && !ReferenceEquals(blank, n)) _tabs.Remove(blank);
        ScrollTabsToEnd();
    }

    private void Copy_Click(object sender, RoutedEventArgs e)
    {
        try
        {
            Clipboard.SetText(Editor.Text ?? "");
            Toast("Texto copiado");
        }
        catch
        {
            Toast("No se pudo copiar");
        }
    }

    // ================= Barra lateral y papelera =================

    private void ToggleSidebar_Click(object sender, RoutedEventArgs e) => SetSidebar(Sidebar.Visibility != Visibility.Visible);

    private void SetSidebar(bool open)
    {
        SidebarCol.Width = new GridLength(open ? 280 : 0);
        Sidebar.Visibility = open ? Visibility.Visible : Visibility.Collapsed;
        if (open) RefreshSidebar();
    }

    private bool FilterNote(object o)
    {
        if (string.IsNullOrWhiteSpace(_search)) return true;
        var n = (Note)o;
        return n.Title.Contains(_search, StringComparison.CurrentCultureIgnoreCase)
            || (n.SavedText ?? "").Contains(_search, StringComparison.CurrentCultureIgnoreCase);
    }

    private void SearchBox_TextChanged(object sender, TextChangedEventArgs e)
    {
        if (!_ready) return;
        _search = SearchBox.Text ?? "";
        _libView.Refresh();
        RefreshSidebar();
    }

    private void RefreshSidebar()
    {
        if (!_ready) return;
        int visible = _trashMode ? _trash.Count : _library.Count(FilterNote);
        EmptyText.Text = _trashMode ? "La papelera está vacía" : (_library.Count == 0 ? "Sin notas" : "Sin resultados");
        EmptyText.Visibility = visible == 0 ? Visibility.Visible : Visibility.Collapsed;
        TrashCount.Text = _trash.Count > 0 ? _trash.Count.ToString() : "";
        TrashLabel.Text = _trashMode ? "Volver a las notas" : "Papelera";
        EmptyTrashBtn.IsEnabled = _trash.Count > 0;
    }

    private void TrashToggle_Click(object sender, RoutedEventArgs e)
    {
        _trashMode = !_trashMode;
        NotesList.Visibility = _trashMode ? Visibility.Collapsed : Visibility.Visible;
        TrashList.Visibility = _trashMode ? Visibility.Visible : Visibility.Collapsed;
        TrashHeader.Visibility = _trashMode ? Visibility.Visible : Visibility.Collapsed;
        SearchBox.Visibility = _trashMode ? Visibility.Collapsed : Visibility.Visible;
        RefreshSidebar();
    }

    private void NoteRow_MouseDown(object sender, MouseButtonEventArgs e)
    {
        if (((FrameworkElement)sender).DataContext is Note n) OpenNote(n);
    }

    private void NoteDelete_Click(object sender, RoutedEventArgs e)
    {
        if (((FrameworkElement)sender).DataContext is Note n) DeleteNote(n);
    }

    private void DeleteNote(Note n)
    {
        if (_tabs.Contains(n))
        {
            if (n.Dirty) n.Text = n.SavedText;
            RemoveTab(n);
        }
        _library.Remove(n);
        n.DeletedAt = Now();
        n.Armed = false;
        _trash.Insert(0, n);
        Persist();
        SyncListSelection();
        Toast("Nota movida a la papelera");
    }

    private void DeleteActive()
    {
        var c = _current;
        if (c == null) return;
        if (_library.Contains(c)) DeleteNote(c);
        else _ = CloseTabAsync(c);
    }

    private void TrashRestore_Click(object sender, RoutedEventArgs e)
    {
        if (!(((FrameworkElement)sender).DataContext is Note n)) return;
        _trash.Remove(n);
        n.DeletedAt = 0;
        n.Armed = false;
        _library.Insert(0, n);
        Persist();
        Toast("Nota restaurada");
    }

    private void TrashDelete_Click(object sender, RoutedEventArgs e)
    {
        if (!(((FrameworkElement)sender).DataContext is Note n)) return;
        if (!n.Armed)
        {
            n.Armed = true;
            var t = new DispatcherTimer { Interval = TimeSpan.FromSeconds(3) };
            t.Tick += (_, _) => { t.Stop(); n.Armed = false; };
            t.Start();
            return;
        }
        _trash.Remove(n);
        Persist();
    }

    private void EmptyTrash_Click(object sender, RoutedEventArgs e)
    {
        if (_trash.Count == 0) return;
        if (!_emptyArmed)
        {
            _emptyArmed = true;
            EmptyTrashBtn.Content = "Confirmar";
            var t = new DispatcherTimer { Interval = TimeSpan.FromSeconds(3) };
            t.Tick += (_, _) => { t.Stop(); _emptyArmed = false; EmptyTrashBtn.Content = "Vaciar"; };
            t.Start();
            return;
        }
        _emptyArmed = false;
        EmptyTrashBtn.Content = "Vaciar";
        _trash.Clear();
        Persist();
    }

    // ================= Avisos y cuadros de diálogo =================

    private void Toast(string msg)
    {
        ToastText.Text = msg;
        ToastBox.Visibility = Visibility.Visible;
        _toastTimer.Stop();
        _toastTimer.Start();
    }

    private Task<string> AskAsync(string title, string body, string cancelKey,
        params (string key, string label, string style)[] buttons)
    {
        if (_dlg != null) return Task.FromResult(cancelKey);

        DlgTitle.Text = title;
        DlgBody.Text = body;
        DlgButtons.Children.Clear();
        Button first = null;
        foreach (var b in buttons)
        {
            var btn = new Button
            {
                Content = b.label,
                MinWidth = 84,
                Margin = new Thickness(8, 0, 0, 0),
                Style = (Style)FindResource(b.style),
            };
            string key = b.key;
            btn.Click += (_, _) => CloseDialog(key);
            DlgButtons.Children.Add(btn);
            if (first == null) first = btn;
        }

        _dlg = new TaskCompletionSource<string>();
        _dlgCancel = cancelKey;
        DialogLayer.Visibility = Visibility.Visible;
        if (first != null)
        {
            Dispatcher.BeginInvoke(new Action(() => first.Focus()), DispatcherPriority.Input);
        }
        return _dlg.Task;
    }

    private void CloseDialog(string key)
    {
        var t = _dlg;
        _dlg = null;
        DialogLayer.Visibility = Visibility.Collapsed;
        t?.TrySetResult(key);
        Dispatcher.BeginInvoke(new Action(() => Editor.Focus()), DispatcherPriority.Input);
    }
}
