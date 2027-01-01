//! # Transport::Environment::Platform::Current: Enum method

impl EnvironmentPlatformEnum {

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

use super::EnvironmentPlatformEnum;
