//! # PlatformSignature::Verify: verify a package's platform code signature
//!
//! ## Contract
//!
//! - `Fn(Path, Kind) -> Result<(), String>`: verifies the package's platform
//!   code signature on the running host and then verifies a detached
//!   `<package>.sig` beside it through `UpdateSignature::Verify::Fn` when one
//!   exists.
//! - Windows (`WindowsInstaller`): calls `WinVerifyTrust` with
//!   `WINTRUST_ACTION_GENERIC_VERIFY_V2` over the package file and refuses a
//!   non-zero status.
//! - macOS: assesses `MacOSDiskImage` with `spctl --assess --type open
//!   --context context:primary-signature`; checks `MacOSPackage` with `pkgutil
//!   --check-signature` and `spctl --assess --type install`.
//! - Linux: verifies a detached `<package>.asc` through `gpg --batch --verify`
//!   when present, otherwise requires a detached `<package>.sig`; refuses a
//!   Linux package with neither.
//! - Refuses a package kind that does not belong to the running host, a missing
//!   or failing host tool, a missing signature and an invalid detached `.sig`
//!   (mechanism: `Result` with `format!` messages).
//!
//! ## Limits
//!
//! - Host tools are located on `PATH` through `Hosted::Process::Run::Block`;
//!   their stdout is ignored and stderr is quoted in the refusal.
//! - Windows revocation checks are off (`WTD_REVOKE_NONE`); the package's
//!   embedded Authenticode certificate chain is still validated.
//! - macOS verifies the disk image's or package's own signature; it does not
//!   mount a disk image to inspect an inner `.app`.

/// Verifies the platform code signature of `Path` as a `Kind` package.
///
/// # Errors
///
/// Returns a message when the package kind does not belong to this host, the
/// host signature tool or API is unavailable, the signature is missing or does
/// not verify, or a detached `.sig` beside the package fails Ed25519
/// verification.
pub fn Fn(Path: &Path, Kind: Kind) -> Result<(), String> {
	let Detached = Detached_Path(Path);

	#[cfg(target_os = "windows")]
	Verify_Windows(Path, Kind)?;

	#[cfg(target_os = "macos")]
	Verify_MacOS(Path, Kind)?;

	#[cfg(target_os = "linux")]
	Verify_Linux(Path, Kind, &Detached)?;

	#[cfg(not(any(
		target_os = "windows",
		target_os = "macos",
		target_os = "linux"
	)))]
	{
		return Err(format!(
			"update: {} cannot be platform-signature verified on this operating \
			 system",
			Path.display()
		));
	}

	if Detached.is_file() {
		let Signature = Hosted::File::Reads::Read::Fn(&Detached)
			.map_err(|Error| {
				format!(
					"update: detached signature {} is unreadable: {Error}",
					Detached.display()
				)
			})?;

		Verify_Detached_Signature(Path, &Signature)?;
	}

	Ok(())
}

/// The `<package>.sig` sibling path of a package.
fn Detached_Path(Path: &Path) -> PathBuf {
	let mut Name =
		Path.file_name().map(|Each| Each.to_os_string()).unwrap_or_default();

	Name.push(".sig");

	Path.with_file_name(Name)
}

/// Runs one host signature tool and refuses a missing tool or non-zero exit.
fn Run_Tool(
	Program: &str,

	Arguments: &[&str],

	Path: &Path,

	Label: &str,
) -> Result<(), String> {
	let Specification = Hosted::Process::Specification::Specification::New(Program)
		.With_Arguments(Arguments.iter().copied());

	match Hosted::Process::Run::Block(
		&Specification,
		&Hosted::Time::Scope::Scope::New(),
	) {
		Ok(Outcome) if Outcome.Success => Ok(()),

		Ok(Outcome) => {
			Err(format!(
				"update: {} failed {} verification: {}",
				Path.display(),
				Label,
				Outcome.Stderr.Text().trim()
			))
		},

		Err(Error) => {
			Err(format!(
				"update: {} could not run {Program} for {Label} verification: \
			 {Error}",
				Path.display()
			))
		},
	}
}

#[cfg(target_os = "windows")]
fn Verify_Windows(Path: &Path, Kind: Kind) -> Result<(), String> {
	if !matches!(Kind, Kind::WindowsInstaller) {
		return Err(format!(
			"update: {} is not a Windows installer package",
			Path.display()
		));
	}

	let Wide: Vec<u16> =
		Path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();

	let mut FileInfo = WINTRUST_FILE_INFO {
		cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
		pcwszFilePath: Wide.as_ptr(),
		hFile: std::ptr::null_mut(),
		pgKnownSubject: std::ptr::null_mut(),
	};

	let mut Data = WINTRUST_DATA {
		cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
		pPolicyCallbackData: std::ptr::null_mut(),
		pSIPClientData: std::ptr::null_mut(),
		dwUIChoice: WTD_UI_NONE,
		fdwRevocationChecks: WTD_REVOKE_NONE,
		dwUnionChoice: WTD_CHOICE_FILE,
		Anonymous: WINTRUST_DATA_0 { pFile: &mut FileInfo },
		dwStateAction: WTD_STATEACTION_VERIFY,
		hWVTStateData: std::ptr::null_mut(),
		pwszURLReference: std::ptr::null_mut(),
		dwProvFlags: WTD_REVOCATION_CHECK_NONE,
		dwUIContext: WTD_UICONTEXT_INSTALL,
		pSignatureSettings: std::ptr::null_mut(),
	};

	let mut Action = WINTRUST_ACTION_GENERIC_VERIFY_V2;

	let Status = unsafe {
		WinVerifyTrust(
			std::ptr::null_mut(),
			&mut Action,
			&mut Data as *mut WINTRUST_DATA as *mut core::ffi::c_void,
		)
	};

	Data.dwStateAction = WTD_STATEACTION_CLOSE;

	unsafe {
		WinVerifyTrust(
			std::ptr::null_mut(),
			&mut Action,
			&mut Data as *mut WINTRUST_DATA as *mut core::ffi::c_void,
		);
	}

	if Status != 0 {
		return Err(format!(
			"update: {} failed Windows Authenticode verification (WinVerifyTrust \
			 0x{:08X})",
			Path.display(),
			Status as u32
		));
	}

	Ok(())
}

#[cfg(target_os = "macos")]
fn Verify_MacOS(Path: &Path, Kind: Kind) -> Result<(), String> {
	let Path_Text = Path.to_string_lossy().into_owned();

	match Kind {
		Kind::MacOSDiskImage => {
			Run_Tool(
				"spctl",
				&[
					"--assess",
					"--type",
					"open",
					"--context",
					"context:primary-signature",
					"--verbose=2",
					Path_Text.as_str(),
				],
				Path,
				"macOS Gatekeeper assessment",
			)?;
		},

		Kind::MacOSPackage => {
			Run_Tool(
				"pkgutil",
				&["--check-signature", Path_Text.as_str()],
				Path,
				"macOS installer package signature",
			)?;

			Run_Tool(
				"spctl",
				&[
					"--assess",
					"--type",
					"install",
					"--verbose=2",
					Path_Text.as_str(),
				],
				Path,
				"macOS Gatekeeper assessment",
			)?;
		},

		_ => {
			return Err(format!(
				"update: {} is not a macOS package",
				Path.display()
			));
		},
	}

	Ok(())
}

#[cfg(target_os = "linux")]
fn Verify_Linux(
	Path: &Path,

	Kind: Kind,

	Detached: &Path,
) -> Result<(), String> {
	if !matches!(Kind, Kind::LinuxDeb | Kind::LinuxRpm | Kind::LinuxAppImage) {
		return Err(format!(
			"update: {} is not a Linux package",
			Path.display()
		));
	}

	let Path_Text = Path.to_string_lossy().into_owned();

	let Asc = format!("{Path_Text}.asc");

	if PathBuf::from(&Asc).is_file() {
		Run_Tool(
			"gpg",
			&["--batch", "--verify", Asc.as_str(), Path_Text.as_str()],
			Path,
			"Linux GPG signature",
		)?;

		Ok(())
	} else if Detached.is_file() {
		// The shared detached `.sig` check in `Fn` verifies it.
		Ok(())
	} else {
		Err(format!(
			"update: {} has no platform signature: expected {} or {}",
			Path.display(),
			Asc,
			Detached.display()
		))
	}
}

#[cfg(test)]
mod Test {
	/// A package kind that belongs to another operating system is refused
	/// before any host signature tool or API runs.
	#[test]
	fn foreign_package_kind_is_refused() {
		let Path = std::path::Path::new("Land_1.2.3_x64.dmg");

		#[cfg(target_os = "windows")]
		assert!(super::Fn(Path, super::Kind::MacOSDiskImage).is_err());

		#[cfg(target_os = "macos")]
		assert!(super::Fn(Path, super::Kind::WindowsInstaller).is_err());

		#[cfg(target_os = "linux")]
		assert!(super::Fn(Path, super::Kind::WindowsInstaller).is_err());
	}

	/// On Linux a package with neither a `.asc` nor a `.sig` sidecar fails
	/// closed instead of being accepted unverified.
	#[cfg(target_os = "linux")]
	#[test]
	fn missing_linux_signature_sidecar_is_refused() {
		let Directory = std::env::temp_dir()
			.join(format!("land-platform-signature-{}", std::process::id()));

		let _ = std::fs::create_dir_all(&Directory);

		let Package = Directory.join("land_1.2.3_amd64.deb");

		if std::fs::write(&Package, b"package").is_ok() {
			assert!(
				super::Fn(&Package, super::Kind::LinuxDeb).is_err(),
				"a Linux package without .asc or .sig must be refused"
			);
		}

		let _ = std::fs::remove_dir_all(&Directory);
	}
}

#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

#[cfg(target_os = "windows")]
use windows_sys::Win32::Security::WinTrust::{
	WINTRUST_ACTION_GENERIC_VERIFY_V2,
	WINTRUST_DATA,
	WINTRUST_DATA_0,
	WINTRUST_FILE_INFO,
	WTD_CHOICE_FILE,
	WTD_REVOCATION_CHECK_NONE,
	WTD_REVOKE_NONE,
	WTD_STATEACTION_CLOSE,
	WTD_STATEACTION_VERIFY,
	WTD_UI_NONE,
	WTD_UICONTEXT_INSTALL,
	WinVerifyTrust,
};

use super::Kind::PlatformSignatureKindEnum as Kind;
use crate::Domain::UpdateSignature::Verify::Fn as Verify_Detached_Signature;
