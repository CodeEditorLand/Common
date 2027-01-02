//! # Route::Dimensions: the canonical ordered route dimension lists
//!
//! ## Contract
//!
//! - `Shells` (4), `Workbenches` (8), `ExtensionHosts` (6), `Transports` (9)
//!   and `Compiles` (6) are the one canonical ordered dimension vocabulary for
//!   routes, presets, profiles and grid projections.
//! - `Validate()` checks that every list is non-empty, unique and set-equal to
//!   the values actually used by `Routes::Const::Const`, `Routes::Extra_Presets::Const`,
//!   `Presets::Const::Const` and `RouteShell::Table::Const`.
//! - Water's combination grid uses ordered prefixes of `Workbenches` (6) and
//!   `ExtensionHosts` (5); the remaining values (`Embedded`, `RemoteWeb`,
//!   `CocoonInProcess`) are the documented finer values emitted under
//!   `dimensions.finer` by Water's route document.
//!
//! ## Limits
//!
//! - Data and pure validation only; route resolution stays in Mountain, Vine,
//!   Water and Wind.

/// Canonical shell dimension values in canonical order.
pub const Shells: [&str; 4] = [
	super::Dimension::Shell::Enum::Tauri.As_Str(),
	super::Dimension::Shell::Enum::Browser.As_Str(),
	super::Dimension::Shell::Enum::Node.As_Str(),
	super::Dimension::Shell::Enum::Electron.As_Str(),
];

/// Canonical workbench dimension values in canonical order.
pub const Workbenches: [&str; 8] = [
	super::Dimension::Workbench::Enum::Server.As_Str(),
	super::Dimension::Workbench::Enum::Static.As_Str(),
	super::Dimension::Workbench::Enum::Bundled.As_Str(),
	super::Dimension::Workbench::Enum::Sky.As_Str(),
	super::Dimension::Workbench::Enum::Desktop.As_Str(),
	super::Dimension::Workbench::Enum::None.As_Str(),
	super::Dimension::Workbench::Enum::Embedded.As_Str(),
	super::Dimension::Workbench::Enum::RemoteWeb.As_Str(),
];

/// Canonical extension-host dimension values in canonical order.
pub const ExtensionHosts: [&str; 6] = [
	super::Dimension::ExtensionHost::Enum::ServerNode.As_Str(),
	super::Dimension::ExtensionHost::Enum::CocoonNode.As_Str(),
	super::Dimension::ExtensionHost::Enum::GroveWASM.As_Str(),
	super::Dimension::ExtensionHost::Enum::WebWorker.As_Str(),
	super::Dimension::ExtensionHost::Enum::None.As_Str(),
	super::Dimension::ExtensionHost::Enum::CocoonInProcess.As_Str(),
];

/// Canonical transport dimension values in canonical order.
pub const Transports: [&str; 9] = [
	super::Dimension::Transport::Enum::ServerWS.As_Str(),
	super::Dimension::Transport::Enum::TauriIPC.As_Str(),
	super::Dimension::Transport::Enum::TauriChannel.As_Str(),
	super::Dimension::Transport::Enum::TauriEvents.As_Str(),
	super::Dimension::Transport::Enum::WebSocketDirect.As_Str(),
	super::Dimension::Transport::Enum::VinegRPC.As_Str(),
	super::Dimension::Transport::Enum::VinegRPCWeb.As_Str(),
	super::Dimension::Transport::Enum::ElectronIPC.As_Str(),
	super::Dimension::Transport::Enum::None.As_Str(),
];

/// Canonical compile dimension values in canonical order.
pub const Compiles: [&str; 6] = [
	super::Dimension::Compile::Enum::Server.As_Str(),
	super::Dimension::Compile::Enum::Static.As_Str(),
	super::Dimension::Compile::Enum::ExtensionHost.As_Str(),
	super::Dimension::Compile::Enum::ExtensionHostWorker.As_Str(),
	super::Dimension::Compile::Enum::IPC.As_Str(),
	super::Dimension::Compile::Enum::Desktop.As_Str(),
];

/// Validates the canonical dimension lists against every authored route, preset
/// and extra preset.
pub fn Validate() -> Result<(), String> {
	for (Label, List) in [
		("Shell", &Shells[..]),
		("Workbench", &Workbenches[..]),
		("ExtensionHost", &ExtensionHosts[..]),
		("Transport", &Transports[..]),
		("Compile", &Compiles[..]),
	] {
		if List.is_empty() {
			return Err(format!("route dimension {Label} is empty"));
		}

		for (Index, Value) in List.iter().enumerate() {
			if Value.is_empty() {
				return Err(format!(
					"route dimension {Label} row {Index} is empty"
				));
			}

			if List.iter().skip(Index + 1).any(|Each| Each == Value) {
				return Err(format!(
					"duplicate route dimension {Label} value {Value}"
				));
			}
		}
	}

	let mut Seen_Shells: Vec<&str> = Vec::new();

	let mut Seen_Workbenches: Vec<&str> = Vec::new();

	let mut Seen_ExtensionHosts: Vec<&str> = Vec::new();

	let mut Seen_Transports: Vec<&str> = Vec::new();

	let mut Seen_Compiles: Vec<&str> = Vec::new();

	let mut Observe = |Shell: &'static str,

	                   Workbench: &'static str,

	                   ExtensionHost: &'static str,

	                   Transport: &'static str| {
		for (Seen, Value) in [
			(&mut Seen_Shells, Shell),
			(&mut Seen_Workbenches, Workbench),
			(&mut Seen_ExtensionHosts, ExtensionHost),
			(&mut Seen_Transports, Transport),
		] {
			if !Seen.contains(&Value) {
				Seen.push(Value);
			}
		}
	};

	for Row in super::Routes::Const::Const.iter() {
		Observe(Row.Shell, Row.Workbench, Row.ExtensionHost, Row.Transport);

		for Atom in Row.Compile {
			if !Seen_Compiles.contains(Atom) {
				Seen_Compiles.push(*Atom);
			}
		}
	}

	for Row in super::Routes::Extra_Presets::Const.iter() {
		Observe(Row.Shell, Row.Workbench, Row.ExtensionHost, Row.Transport);

		for Atom in Row.Compile {
			if !Seen_Compiles.contains(Atom) {
				Seen_Compiles.push(*Atom);
			}
		}
	}

	for Preset in super::Presets::Const::Const.iter() {
		Observe(Preset.Shell, Preset.Workbench, Preset.ExtensionHost, Preset.Transport);

		for Atom in Preset.Compile {
			if !Seen_Compiles.contains(Atom) {
				Seen_Compiles.push(*Atom);
			}
		}
	}

	for Row in super::super::RouteShell::Table::Const.iter() {
		for Atom in Row.Compile {
			if !Seen_Compiles.contains(Atom) {
				Seen_Compiles.push(*Atom);
			}
		}
	}

	for (Label, Observed, Canonical) in [
		("Shell", &Seen_Shells, &Shells[..]),
		("Workbench", &Seen_Workbenches, &Workbenches[..]),
		("ExtensionHost", &Seen_ExtensionHosts, &ExtensionHosts[..]),
		("Transport", &Seen_Transports, &Transports[..]),
		("Compile", &Seen_Compiles, &Compiles[..]),
	] {
		for Value in Observed.iter() {
			if !Canonical.contains(Value) {
				return Err(format!(
					"route {Label} value `{Value}` is missing from the canonical dimension list"
				));
			}
		}

		for Value in Canonical.iter() {
			if !Observed.contains(Value) {
				return Err(format!(
					"canonical route {Label} value `{Value}` is not used by any route, preset or extra preset"
				));
			}
		}
	}

	Ok(())
}
