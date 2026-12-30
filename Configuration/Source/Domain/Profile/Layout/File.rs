//! # Profile::Layout::File: settings, keybindings, global-state and trust file names

/// The user settings file, app-data-relative.
pub mod SettingsFile;

/// The user keybindings file name.
pub mod KeybindingsFile;

/// The global memento file, app-data-relative.
pub mod GlobalStateFile;

/// The user-settings key controlling VS Code's workspace-trust gate.
pub mod TrustSettingKey;

/// The user-settings key controlling VS Code's built-in AI features.
pub mod ChatAIDisabledSettingKey;
