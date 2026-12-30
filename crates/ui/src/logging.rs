pub fn init_logging() {
    let dir = frame_ui::logs_dir();
    let _ = std::fs::create_dir_all(&dir);
    let name = frame_scene::profile::namespace();
    let log_path = dir.join(format!("{name}.log"));
    // Cap log file growth on startup so disk usage never exceeds ~2 MiB.
    if let Ok(meta) = std::fs::metadata(&log_path)
        && meta.len() > 2 * 1024 * 1024
    {
        let backup = dir.join(format!("{name}.prev.log"));
        let _ = std::fs::rename(&log_path, &backup);
    }

    if let Ok(file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        let writer = std::sync::Mutex::new(file);
        tracing_subscriber::fmt()
            .with_target(false)
            .with_ansi(false)
            .with_max_level(tracing::Level::INFO)
            .with_writer(writer)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_target(false)
            .with_max_level(tracing::Level::INFO)
            .init();
    }
}

pub fn install_panic_logging() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!("unhandled panic: {info}");
        default_hook(info);
    }));
}
