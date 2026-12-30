//! # Common::Terminal::Platform: terminal platform detection and matching
//!
//! ## Contract
//!
//! - `Enum`: `Any`, `Windows` or `Unix` — the platform a terminal registry row
//!   applies to.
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
//! - Compile-time detection only in Rust; runtime tests pass `Enum` explicitly
//!   so Windows and Unix behavior are both testable on any host.

/// The platform a terminal registry row applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Enum {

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
pub fn Current() -> Enum {

	if IsWindows() { Enum::Windows } else { Enum::Unix }
}

/// Whether the compile-time host satisfies `Required`.
pub fn Matches(Required:Enum) -> bool {

	match Required {
		Enum::Any => true,

		Enum::Windows => IsWindows(),

		Enum::Unix => !IsWindows(),
	}
}

/// Whether `Host` satisfies `Required`.
pub fn MatchesFor(Host:Enum, Required:Enum) -> bool {

	match Required {
		Enum::Any => true,

		Enum::Windows => Host == Enum::Windows,

		Enum::Unix => Host == Enum::Unix,
	}
}

/// The `terminal.integrated.*` platform key for `Platform`.
pub fn Key(Platform:Enum) -> &'static str {

	match Platform {
		Enum::Windows => "windows",

		Enum::Unix if IsMacOS() => "osx",

		Enum::Unix => "linux",

		Enum::Any => Key(Current()),
	}
}

/// Parses a platform key or Node platform name into `Enum`.
pub fn Parse(Platform:&str) -> Enum {

	match Platform.trim().to_ascii_lowercase().as_str() {
		"windows" | "win32" | "win" => Enum::Windows,

		_ => Enum::Unix,
	}
}
