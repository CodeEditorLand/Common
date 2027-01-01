//! # Common::Terminal::Platform: terminal platform detection and matching
//!
//! ## Contract
//!
//! - `TerminalPlatformEnumType`: `Any`, `Windows` or `Unix` - the platform a
//!   terminal registry row applies to.
//! - `Current() -> Enum`: compile-time host platform through `Hosted::Platform`
//!   (`Windows` when `Is_Windows`, otherwise `Unix`).
//! - `Key(Enum) -> &'static str`: the `terminal.integrated.*` platform suffix
//!   (`windows`, `osx` or `linux`); `Any` resolves through `Current()`.
//! - `Parse(&str) -> Enum`: maps a platform key (`windows`/`win32` ->
//!   `Windows`, `osx`/`darwin`/`linux`/anything else -> `Unix`) for callers
//!   that carry a platform key.
//! - `Matches(Enum) -> bool`: whether the compile-time host satisfies the row's
//!   platform (`Any` matches everywhere).
//!
//! ## Limits
//!
//! - Compile-time detection only in Rust; runtime tests pass
//!   `TerminalPlatformEnumType` explicitly so Windows and Unix behavior are
//!   both testable on any host.

/// The platform a terminal registry row applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TerminalPlatformEnumType {
	/// Applies on every platform.
	Any,

	/// Applies on Windows only.
	Windows,

	/// Applies on macOS and Linux.
	Unix,
}

/// Whether the compile target is Windows.
pub fn IsWindows() -> bool { Hosted::Platform::Is_Windows::Const }

/// Whether the compile target is macOS.
pub fn IsMacOS() -> bool { Hosted::Platform::Is_MacOS::Const }

/// The compile-time host platform.
pub fn Current() -> TerminalPlatformEnumType {
	if IsWindows() {
		TerminalPlatformEnumType::Windows
	} else {
		TerminalPlatformEnumType::Unix
	}
}

/// Whether the compile-time host satisfies `Required`.
pub fn Matches(Required: TerminalPlatformEnumType) -> bool {
	match Required {
		TerminalPlatformEnumType::Any => true,

		TerminalPlatformEnumType::Windows => IsWindows(),

		TerminalPlatformEnumType::Unix => !IsWindows(),
	}
}

/// Whether `Host` satisfies `Required`.
pub fn MatchesFor(
	Host: TerminalPlatformEnumType,

	Required: TerminalPlatformEnumType,
) -> bool {
	match Required {
		TerminalPlatformEnumType::Any => true,

		TerminalPlatformEnumType::Windows => {
			Host == TerminalPlatformEnumType::Windows
		},

		TerminalPlatformEnumType::Unix => {
			Host == TerminalPlatformEnumType::Unix
		},
	}
}

/// The `terminal.integrated.*` platform key for `Platform`.
pub fn Key(Platform: TerminalPlatformEnumType) -> &'static str {
	match Platform {
		TerminalPlatformEnumType::Windows => "windows",

		TerminalPlatformEnumType::Unix if IsMacOS() => "osx",

		TerminalPlatformEnumType::Unix => "linux",

		TerminalPlatformEnumType::Any => Key(Current()),
	}
}

/// Parses a platform key or Node platform name into `TerminalPlatformEnumType`.
pub fn Parse(Platform: &str) -> TerminalPlatformEnumType {
	match Platform.trim().to_ascii_lowercase().as_str() {
		"windows" | "win32" | "win" => TerminalPlatformEnumType::Windows,

		_ => TerminalPlatformEnumType::Unix,
	}
}
