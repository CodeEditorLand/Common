//! # Probe::Terminal::Command: external-terminal command variables and defaults

/// `$COMSPEC` variable naming the Windows external terminal.
pub mod ComSpecVariable;

/// `$TERMINAL` variable naming the Linux external terminal.
pub mod TerminalVariable;

/// `$SHELL` variable naming the Unix default shell.
pub mod ShellVariable;

/// Windows external-terminal default when `COMSPEC` is unset or blank.
pub mod DefaultWindowsCommand;

/// Linux external-terminal default when `TERMINAL` is unset or blank.
pub mod DefaultLinuxCommand;
