#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod logging;

fn main() -> Result<(), String> {
    let mut config = frame_ui::UiAppConfig {
        auto_resume: true,
        ..Default::default()
    };
    let mut transfer = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--minimized" => config.start_minimized = true,
            "--no-resume" => config.auto_resume = false,
            "--seconds" => {
                config.max_seconds = Some(
                    args.next()
                        .and_then(|s| s.parse().ok())
                        .ok_or("Expected seconds")?,
                )
            }
            "--import-preferences" | "--export-preferences" if transfer.is_none() => {
                transfer = Some(arg)
            }
            "--help" => {
                println!(
                    "halcyon-dev [--minimized] [--no-resume] [--seconds N] [--import-preferences | --export-preferences] (HALCYON_PROFILE defaults to dev)"
                );
                return Ok(());
            }
            _ => return Err("Unsupported development option".into()),
        }
    }
    let profile = frame_scene::profile::initialize()?;
    if let Some(action) = transfer {
        let _lock = profile.lock_writer()?;
        return if action == "--import-preferences" {
            profile.import_preferences()
        } else {
            profile.export_preferences()
        };
    }
    let Some(guard) = frame_ui::instance::SingleInstanceGuard::acquire()? else {
        return Ok(());
    };
    logging::init_logging();
    logging::install_panic_logging();
    frame_ui::UiApp::start(config)
        .and_then(|app| app.with_single_instance(guard).run())
        .inspect_err(|e| tracing::error!("{e}"))
}
