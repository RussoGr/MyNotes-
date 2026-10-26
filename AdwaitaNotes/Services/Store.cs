using System;
using System.IO;
using System.Text.Json;
using AdwaitaNotes.Models;

namespace AdwaitaNotes.Services;

/// <summary>Guarda y lee las notas y preferencias en %APPDATA%\BlocDeNotas\data.json</summary>
public class Store
{
    private readonly string _path;
    private static readonly JsonSerializerOptions Options = new JsonSerializerOptions { WriteIndented = true };

    public Store()
    {
        var dir = System.IO.Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "BlocDeNotas");
        try { Directory.CreateDirectory(dir); } catch { }
        _path = System.IO.Path.Combine(dir, "data.json");
    }

    public Data Load()
    {
        try
        {
            if (File.Exists(_path))
            {
                var data = JsonSerializer.Deserialize<Data>(File.ReadAllText(_path));
                if (data != null)
                {
                    data.Notes ??= new System.Collections.Generic.List<NoteDto>();
                    data.Trash ??= new System.Collections.Generic.List<NoteDto>();
                    data.Prefs ??= new Prefs();
                    return data;
                }
            }
        }
        catch
        {
            // Si el archivo está dañado se empieza de cero (se conserva una copia).
            try { File.Copy(_path, _path + ".bak", true); } catch { }
        }
        return new Data();
    }

    public void Save(Data data)
    {
        try
        {
            var tmp = _path + ".tmp";
            File.WriteAllText(tmp, JsonSerializer.Serialize(data, Options));
            File.Move(tmp, _path, true);
        }
        catch
        {
            // No se interrumpe el programa por un fallo al guardar preferencias.
        }
    }
}
