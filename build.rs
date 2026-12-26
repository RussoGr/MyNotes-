fn main() {
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/app.slint", config).expect("no se pudo compilar la interfaz Slint");
    #[cfg(windows)]
    {
        // Sin ventana de consola en Windows (ver también windows_subsystem en main.rs)
    }
}
