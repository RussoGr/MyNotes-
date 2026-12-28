use std::path::PathBuf;

fn cfg() -> slint_build::CompilerConfiguration {
    slint_build::CompilerConfiguration::new().with_style("fluent".into())
}

fn main() {
    // El instalador se compila primero; la app al final (include_modules! apunta a la última).
    slint_build::compile_with_config("ui/setup.slint", cfg()).unwrap();
    slint_build::compile_with_config("ui/app.slint", cfg()).unwrap();

    // Programa que el instalador lleva dentro (vacío si no se indica APP_EXE_PATH)
    println!("cargo:rerun-if-env-changed=APP_EXE_PATH");
    let dst = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("payload.bin");
    match std::env::var("APP_EXE_PATH") {
        Ok(p) if !p.is_empty() => {
            std::fs::copy(&p, &dst).expect("no se pudo copiar APP_EXE_PATH");
        }
        _ => std::fs::write(&dst, []).unwrap(),
    }

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("installer/icono.ico");
        res.set("ProductName", "My Notepad");
        res.set("FileDescription", "My Notepad");
        if let Err(e) = res.compile() {
            println!("cargo:warning=no se pudo incrustar el icono: {e}");
        }
    }
}
