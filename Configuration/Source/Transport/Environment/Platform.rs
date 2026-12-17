//! # Transport::Environment::Platform: the platform
//!
//! ## What this is
//!
//! The platform enum (`Windows`, `MacOS`, `Linux`, `Browser`, `Mobile`,
//! `Unknown`) with `Current()` returning the compile-time target platform.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain enum; `Current()` maps any
//!   non-Windows/macOS/Linux target to `Unknown`.

/// Platform enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {
	Windows,

	MacOS,

	Linux,

	Browser,

	Mobile,

	Unknown,
}

impl Enum {
	/// Gets the current platform.
	pub fn Current() -> Self {
		#[cfg(target_os = "windows")]
		return Self::Windows;

		#[cfg(target_os = "macos")]
		return Self::MacOS;

		#[cfg(target_os = "linux")]
		return Self::Linux;

		#[cfg(all(
			not(target_os = "windows"),
			not(target_os = "macos"),
			not(target_os = "linux")
		))]
		return Self::Unknown;
	}
}
