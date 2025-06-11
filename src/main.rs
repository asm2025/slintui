use slint::ComponentHandle;

mod app {
    use slint::include_modules;

    include_modules!();
}

fn main() -> Result<(), slint::PlatformError> {
    let window = app::MainWindow::new()?;
    window.run()
}
