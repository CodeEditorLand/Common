//! # Probe::Terminal::Unix::UnixFallbackShells: The Unix default-shell search order when `$SHELL` is unset

/// The Unix default-shell search order when `$SHELL` is unset.
pub const Const: &[&str] = &["/bin/zsh", "/bin/bash", "/bin/sh"];
