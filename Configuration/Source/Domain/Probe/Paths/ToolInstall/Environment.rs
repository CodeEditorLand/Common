//! # Probe::ToolInstall::Environment: tool keys and the home environment variable name

/// `$HOME` env var name used by `HomeRelative` and `EnvDir` fallbacks.
pub mod HomeEnv;

/// Tool key for the Homebrew probe rows.
pub mod Homebrew;

/// Tool key for the fnm probe rows.
pub mod Fnm;

/// Tool key for the Volta probe rows.
pub mod Volta;

/// Tool key for the asdf probe rows.
pub mod Asdf;

/// Tool key for nvm's active `NVM_BIN` row.
pub mod Nvm;

/// Tool key for nvm's `versions/node` parent row.
pub mod NvmVersions;

/// Tool key for the shipped/bundled Node probe rows.
pub mod Shipped;
