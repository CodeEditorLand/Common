//! # PlatformSignature::Detect: classify a package by its file extension
//!
//! ## Contract
//!
//! - `Fn(Path) -> Kind::Enum`: maps the lowercased file extension `.exe`/`.msi`
//!   to `WindowsInstaller`, `.dmg` to `MacOSDiskImage`, `.pkg` to
//!   `MacOSPackage`, `.deb` to `LinuxDeb`, `.rpm` to `LinuxRpm`, `.appimage`
//!   to `LinuxAppImage` and every other or missing extension to `Unknown`.
//!
//! ## Limits
//!
//! - Extension only; it does not inspect file content or magic bytes.

/// Classifies `Path` by its file extension.
pub fn Fn(Path:&Path) -> Kind {

	let Extension = Path
		.extension()
		.and_then(|Each| Each.to_str())
		.map(|Each| Each.to_ascii_lowercase());

	match Extension.as_deref() {
		Some("exe" | "msi") => Kind::WindowsInstaller,

		Some("dmg") => Kind::MacOSDiskImage,

		Some("pkg") => Kind::MacOSPackage,

		Some("deb") => Kind::LinuxDeb,

		Some("rpm") => Kind::LinuxRpm,

		Some("appimage") => Kind::LinuxAppImage,

		_ => Kind::Unknown,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn extension_maps_to_package_kind() {
		assert_eq!(
			super::Fn(std::path::Path::new("Land_1.2.3_x64-setup.exe")),

			super::Kind::WindowsInstaller
		);

		assert_eq!(
			super::Fn(std::path::Path::new("Land_1.2.3_x64_en-US.msi")),

			super::Kind::WindowsInstaller
		);

		assert_eq!(
			super::Fn(std::path::Path::new("Land_1.2.3_x64.dmg")),

			super::Kind::MacOSDiskImage
		);

		assert_eq!(
			super::Fn(std::path::Path::new("Land_1.2.3_x64.pkg")),

			super::Kind::MacOSPackage
		);

		assert_eq!(
			super::Fn(std::path::Path::new("land_1.2.3_amd64.deb")),

			super::Kind::LinuxDeb
		);

		assert_eq!(
			super::Fn(std::path::Path::new("land-1.2.3-1.x86_64.rpm")),

			super::Kind::LinuxRpm
		);

		assert_eq!(
			super::Fn(std::path::Path::new("Land-1.2.3-x86_64.AppImage")),

			super::Kind::LinuxAppImage
		);

		assert_eq!(
			super::Fn(std::path::Path::new("update-1.2.3.bin")),

			super::Kind::Unknown
		);

		assert_eq!(
			super::Fn(std::path::Path::new("land_1.2.3_amd64.deb.sha256")),

			super::Kind::Unknown
		);
	}
}

use std::path::Path;

use super::Kind::PlatformSignatureKindEnum as Kind;
