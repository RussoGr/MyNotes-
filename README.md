# Bloc de notas (Adwaita) – versión nativa para Windows

Programa nativo de Windows (C# · WPF · .NET 8) con el aspecto de GNOME/Adwaita.

## Cómo obtener el .exe (sin instalar nada en tu PC)

1. Crea un repositorio **nuevo** en https://github.com/new (puede ser privado).
2. Sube el contenido de esta carpeta (que queden `AdwaitaNotes/` y `.github/` en la raíz del repositorio).
   La forma más fácil: en la página del repositorio vacío elige **uploading an existing file** y arrastra
   las carpetas. Si no ves `.github` (carpeta oculta), activa "Mostrar elementos ocultos" en el Explorador.
3. Entra en la pestaña **Actions**. Se ejecuta sola la tarea **Compilar para Windows** (tarda ~3 min).
   Si no arranca, ábrela y pulsa **Run workflow**.
4. Cuando salga la palomita verde, abre esa ejecución y baja a **Artifacts**: descarga **BlocDeNotas-Windows**.
5. Descomprime el .zip: dentro está `BlocDeNotas.exe`. Doble clic y listo (no necesita instalación).

Si la tarea sale en rojo, abre el paso que falló, copia el error y pásamelo para corregirlo.

### Versión descargable permanente
En la pestaña **Releases** puedes crear una versión con la etiqueta `v1.0.0` y el .exe se adjunta solo.

## Datos
Tus notas y preferencias se guardan en `%APPDATA%\BlocDeNotas\data.json`.

## Atajos
Ctrl+N nueva · Ctrl+W cerrar pestaña · Ctrl+S guardar · Ctrl+Mayús+S guardar como · Ctrl+O abrir ·
Ctrl+F buscar · Ctrl+B barra lateral · Ctrl+D a la papelera · Ctrl+Tab cambiar de pestaña.
También puedes arrastrar archivos a la ventana para abrirlos.

## Ajuste posible
Si al maximizar la ventana ves un borde vacío o se corta en los bordes, cambia `MaxInset` en
`MainWindow.xaml.cs`.
