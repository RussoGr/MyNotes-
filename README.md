# My Notepad (Rust + Slint, Material 3 Expressive)

Versión nativa del bloc de notas, sin navegador ni WebView. Un solo `.exe`.

## Compilar el .exe en Windows con GitHub
1. Sube TODO el contenido de esta carpeta a tu repositorio (incluida la carpeta `.github`; si no se sube
   arrastrando, usa *Add file → Create new file* y crea `.github/workflows/build.yml` pegando su contenido).
2. Ve a la pestaña **Actions** → «Compilar para Windows» → espera el check verde (la primera vez tarda ~8 min).
3. Entra a la ejecución y baja el artefacto **instalador-windows** (un .zip con `Instalar-My-Notepad.exe`).

## Compilar en tu PC (opcional)
Instala Rust desde https://rustup.rs y ejecuta `cargo run --release`.

## Datos
Las notas, la papelera y los ajustes se guardan en `%APPDATA%\BlocDeNotas\datos.json`.

## Atajos
Ctrl+N nueva · Ctrl+W cerrar pestaña · Ctrl+S guardar · Ctrl+Shift+S guardar como · Ctrl+O abrir ·
Ctrl+F buscar · Ctrl+D mover a la papelera · Ctrl+B barra lateral
