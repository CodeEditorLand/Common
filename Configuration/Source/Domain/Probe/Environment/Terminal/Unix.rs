//! # Probe::Terminal::Unix: Unix shell discovery paths and fallback order

/// The Unix shell paths `LocalPTYGetProfiles` probes, in order.
pub mod UnixShells;

/// The Unix default-shell search order when `$SHELL` is unset.
pub mod UnixFallbackShells;

/// The final Unix default-shell fallback and unset-`$SHELL` profile default.
pub mod UnixShellFallback;

/// The system shell list read by `LocalPTYGetProfiles`.
pub mod ShellsFile;
