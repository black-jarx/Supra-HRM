pub mod components;
pub mod state;
pub mod theme;
pub mod views;

pub use state::SupraApp;

gpui::actions!(
    supra_hrm,
    [
        TogglePalette,
        ToggleSidebar,
        ToggleRedaction,
        ToggleTheme,
        ToggleShortcuts,
        DismissOverlay,
    ]
);
