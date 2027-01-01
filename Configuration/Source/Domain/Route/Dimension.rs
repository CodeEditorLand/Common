//! # Route::Dimension: the one closed enum family for the route dimensions
//!
//! ## Contract
//!
//! - `Shell::Enum` (`Tauri`, `Browser`, `Node`, `Electron`), `Workbench::Enum`
//!   (`Server`, `Static`, `Bundled`, `Sky`, `Desktop`, `None`, `Embedded`,
//!   `RemoteWeb`), `ExtensionHost::Enum` (`ServerNode`, `CocoonNode`,
//!   `GroveWASM`, `WebWorker`, `None`, `CocoonInProcess`) and `Transport::Enum`
//!   (`ServerWS`, `TauriIPC`, `TauriChannel`, `TauriEvents`, `WebSocketDirect`,
//!   `VinegRPC`, `VinegRPCWeb`, `ElectronIPC`, `None`) are the one closed route
//!   dimension families, declared through `Carrier::Define_Closed_Module!` with
//!   canonical `ALL`, `As_Str` and `From_Str`.
//! - `Dimensions::{Shells,Workbenches,ExtensionHosts,Transports}` are the
//!   ordered projections of these enums; Mountain's `Route::Dimension::*`
//!   re-exports the enums and delegates its spelling helpers; Water's
//!   route-grid constants derive from `Dimensions`; Wind's TypeScript dimension
//!   types are projected by `Route::Project`.
//! - `Validate()` proves every authored route, preset and extra preset
//!   dimension parses through the closed enum families.
//!
//! ## Limits
//!
//! - Declaration and validation only; route resolution stays in Mountain and
//!   policy resolution stays in Vine.

Carrier::Define_Closed_Module!(Shell, Tauri, Browser, Node, Electron);

Carrier::Define_Closed_Module!(
	Workbench, Server, Static, Bundled, Sky, Desktop, None, Embedded, RemoteWeb
);

Carrier::Define_Closed_Module!(
	ExtensionHost,
	ServerNode,
	CocoonNode,
	GroveWASM,
	WebWorker,
	None,
	CocoonInProcess
);

Carrier::Define_Closed_Module!(
	Transport,
	ServerWS,
	TauriIPC,
	TauriChannel,
	TauriEvents,
	WebSocketDirect,
	VinegRPC,
	VinegRPCWeb,
	ElectronIPC,
	None
);

/// Validates that every authored route, preset and extra preset dimension is a
/// member of the closed enum families.
pub fn Validate() -> Result<(), String> {
	let Check = |Label: &str, Value: &str, Known: bool| -> Result<(), String> {
		match Known {
			true => Ok(()),

			false => {
				Err(format!(
					"route {Label} value `{Value}` is not a member of Common::Domain::Route::Dimension"
				))
			},
		}
	};

	for Row in super::Routes::Const.iter() {
		Check("Shell", Row.Shell, Shell::Enum::From_Str(Row.Shell).is_some())?;

		Check(
			"Workbench",
			Row.Workbench,
			Workbench::Enum::From_Str(Row.Workbench).is_some(),
		)?;

		Check(
			"ExtensionHost",
			Row.ExtensionHost,
			ExtensionHost::Enum::From_Str(Row.ExtensionHost).is_some(),
		)?;

		Check(
			"Transport",
			Row.Transport,
			Transport::Enum::From_Str(Row.Transport).is_some(),
		)?;
	}

	for Row in super::Routes::Extra_Presets.iter() {
		Check("Shell", Row.Shell, Shell::Enum::From_Str(Row.Shell).is_some())?;

		Check(
			"Workbench",
			Row.Workbench,
			Workbench::Enum::From_Str(Row.Workbench).is_some(),
		)?;

		Check(
			"ExtensionHost",
			Row.ExtensionHost,
			ExtensionHost::Enum::From_Str(Row.ExtensionHost).is_some(),
		)?;

		Check(
			"Transport",
			Row.Transport,
			Transport::Enum::From_Str(Row.Transport).is_some(),
		)?;
	}

	for Preset in super::Presets::Const.iter() {
		Check("Shell", Preset.1, Shell::Enum::From_Str(Preset.1).is_some())?;

		Check(
			"Workbench",
			Preset.2,
			Workbench::Enum::From_Str(Preset.2).is_some(),
		)?;

		Check(
			"ExtensionHost",
			Preset.3,
			ExtensionHost::Enum::From_Str(Preset.3).is_some(),
		)?;

		Check(
			"Transport",
			Preset.4,
			Transport::Enum::From_Str(Preset.4).is_some(),
		)?;
	}

	Ok(())
}
