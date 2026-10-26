using System.Windows;
using System.Windows.Threading;

namespace AdwaitaNotes;

public partial class App : Application
{
    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);

        // Si algo falla al abrir, se muestra el mensaje en vez de cerrarse en silencio.
        DispatcherUnhandledException += OnUnhandled;
        AppDomain.CurrentDomain.UnhandledException += (s, args) =>
            ShowError(args.ExceptionObject as Exception);

        try
        {
            var window = new MainWindow();
            MainWindow = window;
            window.Show();
        }
        catch (Exception ex)
        {
            ShowError(ex);
            Shutdown(1);
        }
    }

    private void OnUnhandled(object sender, DispatcherUnhandledExceptionEventArgs e)
    {
        ShowError(e.Exception);
        e.Handled = true;
    }

    private static void ShowError(Exception ex)
    {
        if (ex == null) return;
        MessageBox.Show(
            "Ocurrió un error:\n\n" + ex,
            "Bloc de notas",
            MessageBoxButton.OK,
            MessageBoxImage.Error);
    }
}
