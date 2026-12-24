//! # Window::DTO::Session: browser-tab and quick-pick/input-box session DTOs

/// One browser tab open in the workbench (proposed `window.browserTabs`
/// surface).
pub mod BrowserTab;

/// The observable state of a live quick-pick controller session
/// (`window.createQuickPick`).
pub mod QuickPickSession;

/// The observable state of a live input-box controller session
/// (`window.createInputBox`).
pub mod InputBoxSession;
