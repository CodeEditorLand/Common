//! # Probe::Terminal::WindowsEnv: Windows root environment variables and fallbacks

/// `%SystemRoot%` variable.
pub mod SystemRootVariable;

/// `%SystemRoot%` fallback when the variable is unset.
pub mod SystemRootFallback;

/// `%ProgramFiles%` variable.
pub mod ProgramFilesVariable;

/// `%ProgramFiles%` fallback when the variable is unset.
pub mod ProgramFilesFallback;

/// `%LOCALAPPDATA%` variable.
pub mod LocalAppDataVariable;

/// `%LOCALAPPDATA%` fallback when the variable is unset.
pub mod LocalAppDataFallback;
