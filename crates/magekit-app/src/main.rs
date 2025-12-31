//! MageKit Explorer - Main Application

mod app;
mod components;
mod pages;
mod state;
mod theme;

use app::RootView;
use gpui::*;
use gpui_component::theme::Theme;
use state::AppState;
use std::fs;
use std::panic;

fn setup_panic_hook() {
    let default_hook = panic::take_hook();

    panic::set_hook(Box::new(move |panic_info| {
        // Get panic message
        let payload = panic_info.payload();
        let message = if let Some(s) = payload.downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = payload.downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic".to_string()
        };

        // Get location
        let location = if let Some(loc) = panic_info.location() {
            format!("{}:{}:{}", loc.file(), loc.line(), loc.column())
        } else {
            "Unknown location".to_string()
        };

        // Log to tracing
        tracing::error!("Application panicked: {} at {}", message, location);

        // Write crash report to file
        if let Ok(crash_dir) = magekit_core::paths::AppPaths::crash_reports_dir() {
            let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
            let crash_file = crash_dir.join(format!("crash_{}.txt", timestamp));

            let report = format!(
                "MageKit Explorer Crash Report\n\
                 ================================\n\
                 Time: {}\n\
                 Message: {}\n\
                 Location: {}\n\
                 \n\
                 Backtrace:\n\
                 {:?}\n",
                chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                message,
                location,
                std::backtrace::Backtrace::capture()
            );

            if let Err(e) = fs::write(&crash_file, report) {
                eprintln!("Failed to write crash report: {}", e);
            } else {
                eprintln!("Crash report written to: {:?}", crash_file);
            }
        }

        // Call the default hook
        default_hook(panic_info);
    }));
}

fn main() {
    // Setup panic hook for crash reporting
    setup_panic_hook();

    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("magekit=debug".parse().unwrap()),
        )
        .init();

    tracing::info!("Starting MageKit Explorer");

    // Ensure application directories exist
    if let Err(e) = magekit_core::paths::AppPaths::ensure_dirs() {
        eprintln!("Failed to create application directories: {}", e);
        std::process::exit(1);
    }

    // Create tokio runtime for async operations
    let runtime = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
    let _guard = runtime.enter();

    // Start GPUI app
    Application::new().with_assets(gpui_component_assets::Assets).run(|app: &mut App| {
        // Initialize gpui-component
        gpui_component::init(app);

        // Initialize app state
        let state = AppState::new();

        // Sync initial theme
        app.update_global::<Theme, _>(|theme, _| {
            theme.mode = state.theme_mode;
        });

        app.set_global(state);

        // Open main window
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Point::default(),
                size: Size {
                    width: px(1200.0),
                    height: px(800.0),
                },
            })),
            titlebar: Some(TitlebarOptions {
                title: Some("MageKit Explorer".into()),
                appears_transparent: true,
                traffic_light_position: Some(Point {
                    x: px(9.0),
                    y: px(9.0),
                }),
            }),
            ..Default::default()
        };

        app.open_window(options, |_window, cx| cx.new(|cx| RootView::new(cx)))
            .unwrap();
    });
}
