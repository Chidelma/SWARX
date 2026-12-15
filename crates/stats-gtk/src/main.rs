#[cfg(target_os = "linux")]
fn main() -> gtk::glib::ExitCode {
    stats_gtk::StatsApplication::run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("The GTK version of Stats runs only on Linux.");
    std::process::ExitCode::FAILURE
}
