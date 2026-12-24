//! # Probe::Root::Root: home-relative application-support roots and table

/// The product directory name appended to a resolved root.
pub mod AppName;

/// Home-relative root for macOS application support.
pub mod MacAppSupport;

/// Home-relative fallback root for XDG config.
pub mod XdgConfig;

/// Home-relative fallback root for XDG data.
pub mod XdgData;

/// Home-relative application-support roots gated on a Land segment.
pub mod Table;

/// The legacy pre-rename home-relative root, trusted unconditionally.
pub mod Legacy;

/// The Windows `Program Files` fallback when the environment variable is
/// unset.
pub mod WindowsProgramFiles;
