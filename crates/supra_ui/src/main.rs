use std::path::PathBuf;

use clap::Parser;
use gpui::{
    px, size, App, AppContext, Application, Bounds, KeyBinding, WindowBounds, WindowOptions,
};
use supra_ui::{
    DismissOverlay, SupraApp, TogglePalette, ToggleRedaction, ToggleShortcuts, ToggleSidebar,
    ToggleTheme,
};

#[derive(Parser, Debug)]
#[command(name = "supra-hrm", version, about = "Supra HRM — Native GPUI + SQLite Desktop HRIS")]
struct Cli {
    /// Path to SQLite database file
    #[arg(long, default_value = "supra_hrm.db")]
    db: PathBuf,

    /// Populate deterministic demo data across all 12 HR modules
    #[arg(long)]
    seed_demo: bool,
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();

    Application::new().run(move |cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("ctrl-k", TogglePalette, None),
            KeyBinding::new("cmd-k", TogglePalette, None),
            KeyBinding::new("ctrl-b", ToggleSidebar, None),
            KeyBinding::new("cmd-b", ToggleSidebar, None),
            KeyBinding::new("ctrl-r", ToggleRedaction, None),
            KeyBinding::new("cmd-r", ToggleRedaction, None),
            KeyBinding::new("ctrl-shift-t", ToggleTheme, None),
            KeyBinding::new("shift-/", ToggleShortcuts, None),
            KeyBinding::new("escape", DismissOverlay, None),
        ]);

        let bounds = Bounds::centered(None, size(px(1360.0), px(860.0)), cx);
        let db_path = cli.db.clone();
        let seed_demo = cli.seed_demo;

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_window, cx| cx.new(|cx| SupraApp::new(db_path.clone(), seed_demo, cx)),
        )
        .expect("failed to open Supra HRM window");

        cx.activate(true);
    });
}
