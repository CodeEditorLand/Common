//! # Window::DTO::State: window state, colour-theme and serde default DTOs

/// The kind of the active colour theme, matching VS Code's
/// `ColorThemeKind`.
pub mod ColorThemeKind;

/// The workbench window state.
pub mod WindowState;

/// The active colour theme.
pub mod ColorTheme;

/// Default focus flag used when `IsFocused` is absent from serialized input.
mod DefaultFocused;

/// Default active flag used when `IsActive` is absent from serialized input.
mod DefaultActive;

/// Default zoom level used when `ZoomLevel` is absent from serialized input.
mod DefaultZoomLevel;

/// The persisted main-window state wire shape.
///
/// Mirrors the Mountain `ApplicationState::DTO::WindowStateDTO` payload:
/// focus, active, fullscreen and zoom. The main window starts focused and
/// active; `IsFullScreen` defaults to `false` and `ZoomLevel` to `0.0`.
pub mod WindowStateSnapshot;
