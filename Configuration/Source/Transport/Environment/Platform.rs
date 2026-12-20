//! # Transport::Environment::Platform: the platform
//!
//! ## Contract
//!
//! - `Enum` names `Windows`, `MacOS`, `Linux`, `Browser`, `Mobile` and
//!   `Unknown`.
//! - `Current() -> Enum` returns the compile-time target platform and maps any
//!   other target to `Unknown` (mechanism: `#[cfg(target_os = ...)]` returns).
//!
//! ## Limits
//!
//! - Never returns `Browser` or `Mobile` from `Current()`; those variants are
//!   supplied by the caller.

/// Platform enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {

	/// Windows.
	Windows,

	/// macOS.
	MacOS,

	/// Linux.
	Linux,

	/// A web browser.
	Browser,

	/// A mobile platform.
	Mobile,

	/// Any other or undetected platform.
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
