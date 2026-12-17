#[cfg(target_os = "linux")]
fn main() -> gtk::glib::ExitCode {
    swarx_gtk::SwarxApplication::run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("The GTK version of Swarx runs only on Linux.");
    std::process::ExitCode::FAILURE
}
