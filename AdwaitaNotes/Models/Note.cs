using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Globalization;
using System.Runtime.CompilerServices;

namespace AdwaitaNotes.Models;

/// <summary>Una nota. Se usa tanto en las pestañas como en la barra lateral y la papelera.</summary>
public class Note : INotifyPropertyChanged
{
    public event PropertyChangedEventHandler PropertyChanged;

    private void On([CallerMemberName] string name = null)
    {
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(name));
    }

    public string Id { get; set; } = Guid.NewGuid().ToString("N");

    private string _title = "Sin título";
    public string Title
    {
        get => _title;
        set { if (_title == value) return; _title = value; On(); }
    }

    // Texto actual (lo que se ve en el editor).
    private string _text = "";
    public string Text
    {
        get => _text;
        set
        {
            if (_text == value) return;
            _text = value;
            On(); On(nameof(Dirty));
        }
    }

    // Último texto guardado. Solo esto se guarda en el disco.
    private string _saved = "";
    public string SavedText
    {
        get => _saved;
        set
        {
            if (_saved == value) return;
            _saved = value;
            On(); On(nameof(Dirty));
        }
    }

    // true mientras la nota nunca se haya guardado.
    private bool _fresh = true;
    public bool Fresh
    {
        get => _fresh;
        set { if (_fresh == value) return; _fresh = value; On(); On(nameof(Subtitle)); }
    }

    // Ruta del archivo en el disco (si se abrió o se guardó como archivo).
    public string FilePath { get; set; }

    private long _updated;
    public long Updated
    {
        get => _updated;
        set { _updated = value; On(); On(nameof(DateLabel)); }
    }

    public long DeletedAt { get; set; }
    public int Caret { get; set; }

    private bool _renaming;
    public bool IsRenaming
    {
        get => _renaming;
        set { if (_renaming == value) return; _renaming = value; On(); }
    }

    private bool _armed;
    public bool Armed
    {
        get => _armed;
        set { if (_armed == value) return; _armed = value; On(); }
    }

    public bool Dirty => _text != _saved;

    public string Subtitle => _fresh ? "Sin guardar" : "Modificado";

    public string DateLabel
    {
        get
        {
            if (_updated <= 0) return "";
            var d = DateTimeOffset.FromUnixTimeMilliseconds(_updated).LocalDateTime;
            return d.ToString("d MMM · HH:mm", CultureInfo.CurrentCulture);
        }
    }

    public NoteDto ToDto() => new NoteDto
    {
        Id = Id,
        Title = Title,
        Text = SavedText,
        FilePath = FilePath,
        Updated = Updated,
        DeletedAt = DeletedAt,
    };

    public static Note FromDto(NoteDto d) => new Note
    {
        Id = string.IsNullOrEmpty(d.Id) ? Guid.NewGuid().ToString("N") : d.Id,
        Title = string.IsNullOrWhiteSpace(d.Title) ? "Sin título" : d.Title,
        Text = d.Text ?? "",
        SavedText = d.Text ?? "",
        Fresh = false,
        FilePath = d.FilePath,
        Updated = d.Updated,
        DeletedAt = d.DeletedAt,
    };
}

public class NoteDto
{
    public string Id { get; set; }
    public string Title { get; set; }
    public string Text { get; set; }
    public string FilePath { get; set; }
    public long Updated { get; set; }
    public long DeletedAt { get; set; }
}

public class Prefs
{
    public string Theme { get; set; } = "auto";   // auto | light | dark
    public bool Narrow { get; set; }
    public bool Mono { get; set; }
    public double Transp { get; set; } = 0.86;    // 0.55 – 1.0 (1 = sin transparencia)
}

public class Data
{
    public List<NoteDto> Notes { get; set; } = new List<NoteDto>();
    public List<NoteDto> Trash { get; set; } = new List<NoteDto>();
    public Prefs Prefs { get; set; } = new Prefs();
}
