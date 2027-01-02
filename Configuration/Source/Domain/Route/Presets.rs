//! # Route::Presets: the one typed route preset, alias and extra-preset row table
//!
//! ## Contract
//!
//! - `Rows: [Row; 37]`: the one authored table of 23 route presets interleaved
//!   with 12 route aliases in `Routes::Named_Rows` order, followed by the two
//!   extra presets `Legacy` and `Offline` (`Kind::Preset`, `Kind::Alias`,
//!   `Kind::ExtraPreset`).
//! - Derived const views: `Const: [Row; 23]` (preset rows), `Named_Rows: [Row; 35]`
//!   (presets plus aliases, preserving `Routes::Rows()` order),
//!   `Extra_Presets: [Row; 2]` and `Representative: [(&str, &str); 23]`. No
//!   second literal preset, named, extra-preset or representative table lives in
//!   `Routes.rs`.
//! - `Row` carries typed dimensions, `Compile` atoms, typed `Axes`, closed
//!   `Policy`, alias `Base` and the representative Wind route id. Alias rows
//!   leave dimensions, compile atoms and representative empty; extra-preset rows
//!   carry their dimensions and axes and no representative.
//! - `MUST` remain the single authored source for `Routes::{Named_Rows,
//!   Extra_Presets, Representative, Find_Named, Find_Extra_Preset, Preset_Shape,
//!   All_Presets}`, `Maintain::Build::Resolution::Route::Parse`,
//!   `Derive::Transport::Extract::Entry::CommonRoute` and Mountain route lookup.
//!
//! ## Limits
//!
//! - Data only; route/policy validation stays in `Routes::Validate`, dimension
//!   membership in `Dimension::Validate`, and rendering in `Project`.
//!
//! Because: one typed row table removes the hand-maintained preset, named,
//! extra-preset and representative views while keeping every historical accessor
//! path stable.

/// Closed kind discriminator for one row in the unified route preset table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	/// One of the 23 canonical route presets.
	Preset,

	/// One route alias resolving to a numbered route base.
	Alias,

	/// One extra Wind preset (`Legacy` or `Offline`).
	ExtraPreset,
}

/// One route preset, route alias or extra preset row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
	/// Preset, alias or extra-preset name.
	pub Name: &'static str,

	/// Row kind in the unified table.
	pub Kind: Kind,

	/// Shell dimension (empty for an alias row).
	pub Shell: &'static str,

	/// Workbench dimension (empty for an alias row).
	pub Workbench: &'static str,

	/// Extension-host dimension (empty for an alias row).
	pub ExtensionHost: &'static str,

	/// Transport dimension (empty for an alias row).
	pub Transport: &'static str,

	/// Rest/Sky compile flavours (empty for an alias row).
	pub Compile: &'static [&'static str],

	/// Typed route axes.
	pub Axes: Axes,

	/// Closed route policy.
	pub Policy: PolicyKind::Enum,

	/// Canonical numbered route base for an alias row; empty otherwise.
	pub Base: &'static str,

	/// Representative Wind route id for a preset row; empty otherwise.
	pub Representative: &'static str,
}

/// Empty const seed used by the derived views.
const Empty: Row = Row {
	Name: "",
	Kind: Kind::Preset,
	Shell: "",
	Workbench: "",
	ExtensionHost: "",
	Transport: "",
	Compile: &[],
	Axes: Axes::None,
	Policy: PolicyKind::Enum::Disabled,
	Base: "",
	Representative: "",
};

/// The one authored route preset, alias and extra-preset row table.
pub const Rows: [Row; 37] = [
	Row {
		Name: "Server",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R2",
	},

	Row {
		Name: "ServerBrowser",

		Kind: Kind::Preset,

		Shell: "Browser",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R1",
	},

	Row {
		Name: "ServerNode",

		Kind: Kind::Preset,

		Shell: "Node",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R1",
	},

	Row {
		Name: "Static",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R4",
	},

	Row {
		Name: "Sidecar",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R3",
	},

	Row {
		Name: "Sky",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R45",
	},

	Row {
		Name: "Bundled",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R14",
	},

	Row {
		Name: "Embedded",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Embedded",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R30",
	},

	Row {
		Name: "Electron",

		Kind: Kind::Preset,

		Shell: "Electron",

		Workbench: "Desktop",

		ExtensionHost: "ServerNode",

		Transport: "ElectronIPC",

		Compile: &["Desktop"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R7",
	},

	Row {
		Name: "Grove",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "GroveWASM",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R6",
	},

	Row {
		Name: "GroveWeb",

		Kind: Kind::Preset,

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "GroveWASM",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R18",
	},

	Row {
		Name: "IPC",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "TauriChannel",

		Compile: &["IPC"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R44",
	},

	Row {
		Name: "Minimal",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Embedded",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R31",
	},

	Row {
		Name: "Worker",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R10",
	},

	Row {
		Name: "WorkerBrowser",

		Kind: Kind::Preset,

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "WebWorker",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R23",
	},

	Row {
		Name: "VinegRPC",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R47",
	},

	Row {
		Name: "VinegRPCWeb",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R48",
	},

	Row {
		Name: "SkyVinegRPCWeb",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R46",
	},

	Row {
		Name: "BundledVinegRPCWeb",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R49",
	},

	Row {
		Name: "WorkerVinegRPCWeb",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R50",
	},

	Row {
		Name: "Remote",

		Kind: Kind::Preset,

		Shell: "Tauri",

		Workbench: "RemoteWeb",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Remote,

		Base: "",

		Representative: "R12",
	},

	Row {
		Name: "NodeBridge",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Bridge,

		Base: "R24-NodeBridge",

		Representative: "",
	},

	Row {
		Name: "RustParent",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "R24-RustParent",

		Representative: "",
	},

	Row {
		Name: "Headless",

		Kind: Kind::Preset,

		Shell: "Node",

		Workbench: "None",

		ExtensionHost: "CocoonNode",

		Transport: "WebSocketDirect",

		Compile: &["ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R33",
	},

	Row {
		Name: "HeadlessWorker",

		Kind: Kind::Preset,

		Shell: "Node",

		Workbench: "None",

		ExtensionHost: "WebWorker",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R34",
	},

	Row {
		Name: "MultiWindow",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "R35",

		Representative: "",
	},

	Row {
		Name: "MultiWorkspace",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "R36",

		Representative: "",
	},

	Row {
		Name: "MultiHost",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "R37",

		Representative: "",
	},

	Row {
		Name: "Portable",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "R39",

		Representative: "",
	},

	Row {
		Name: "Offline",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "R40",

		Representative: "",
	},

	Row {
		Name: "HotReload",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "R41",

		Representative: "",
	},

	Row {
		Name: "Smoke",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "R42",

		Representative: "",
	},

	Row {
		Name: "WebWorker",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "R10",

		Representative: "",
	},

	Row {
		Name: "GroveWASM",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Base: "R6",

		Representative: "",
	},

	Row {
		Name: "InProcess",

		Kind: Kind::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "R32",

		Representative: "",
	},

	Row {
		Name: "Legacy",

		Kind: Kind::ExtraPreset,

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "TauriEvents",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "",
	},

	Row {
		Name: "Offline",

		Kind: Kind::ExtraPreset,

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "None",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes { Hosts: "", Windows: "", Workspace: "", Offline: true },

		Policy: PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "",
	},

];

/// The 23 preset rows in canonical table order.
pub const Const: [Row; 23] = Preset_Rows();

/// The 35 named rows (presets and aliases) in `Routes::Rows()` order.
pub const Named_Rows: [Row; 35] = Named_Rows_Of();

/// The two extra presets `Legacy` and `Offline`.
pub const Extra_Presets: [Row; 2] = Extra_Presets_Of();

/// The representative Wind route id for each of the 23 route presets.
pub const Representative: [(&'static str, &'static str); 23] =
	Representative_Rows();

const fn Preset_Rows() -> [Row; 23] {
	let mut Out: [Row; 23] = [Empty; 23];

	let mut Index = 0usize;

	let mut Out_Index = 0usize;

	while Index < Rows.len() {
		if matches!(Rows[Index].Kind, Kind::Preset) {
			Out[Out_Index] = Rows[Index];

			Out_Index += 1;
		}

		Index += 1;
	}

	Out
}

const fn Named_Rows_Of() -> [Row; 35] {
	let mut Out: [Row; 35] = [Empty; 35];

	let mut Index = 0usize;

	let mut Out_Index = 0usize;

	while Index < Rows.len() {
		if !matches!(Rows[Index].Kind, Kind::ExtraPreset) {
			Out[Out_Index] = Rows[Index];

			Out_Index += 1;
		}

		Index += 1;
	}

	Out
}

const fn Extra_Presets_Of() -> [Row; 2] {
	let mut Out: [Row; 2] = [Empty; 2];

	let mut Index = 0usize;

	let mut Out_Index = 0usize;

	while Index < Rows.len() {
		if matches!(Rows[Index].Kind, Kind::ExtraPreset) {
			Out[Out_Index] = Rows[Index];

			Out_Index += 1;
		}

		Index += 1;
	}

	Out
}

const fn Representative_Rows() -> [(&'static str, &'static str); 23] {
	let mut Out: [(&'static str, &'static str); 23] = [("", ""); 23];

	let mut Index = 0usize;

	let mut Out_Index = 0usize;

	while Index < Rows.len() {
		if matches!(Rows[Index].Kind, Kind::Preset) {
			Out[Out_Index] = (Rows[Index].Name, Rows[Index].Representative);

			Out_Index += 1;
		}

		Index += 1;
	}

	Out
}

/// Validates the unified preset table: typed rows, unique names per kind,
/// complete preset/extra fields and alias bases.
pub fn Validate() -> Result<(), String> {
	let mut Presets: Vec<&'static str> = Vec::new();

	let mut Aliases: Vec<&'static str> = Vec::new();

	let mut Extras: Vec<&'static str> = Vec::new();

	for (Index, Row) in Rows.iter().enumerate() {
		if Row.Name.is_empty() {
			return Err(format!("preset table row {Index} has an empty name"));
		}

		match Row.Kind {
			Kind::Preset => {
				if Row.Shell.is_empty()
					|| Row.Workbench.is_empty()
					|| Row.ExtensionHost.is_empty()
					|| Row.Transport.is_empty()
					|| Row.Compile.is_empty()
					|| Row.Representative.is_empty()
				{
					return Err(format!("preset row {} has an empty field", Row.Name));
				}

				if !Row.Base.is_empty() {
					return Err(format!("preset row {} must not have a base route", Row.Name));
				}

				if Presets.contains(&Row.Name) {
					return Err(format!("duplicate preset row {}", Row.Name));
				}

				Presets.push(Row.Name);
			},

			Kind::Alias => {
				if Row.Base.is_empty() {
					return Err(format!("alias row {} has no base route", Row.Name));
				}

				if !Row.Representative.is_empty() {
					return Err(format!("alias row {} must not carry a representative route", Row.Name));
				}

				if Aliases.contains(&Row.Name) {
					return Err(format!("duplicate alias row {}", Row.Name));
				}

				Aliases.push(Row.Name);
			},

			Kind::ExtraPreset => {
				if Row.Shell.is_empty()
					|| Row.Workbench.is_empty()
					|| Row.ExtensionHost.is_empty()
					|| Row.Transport.is_empty()
					|| Row.Compile.is_empty()
				{
					return Err(format!("extra preset row {} has an empty field", Row.Name));
				}

				if !Row.Base.is_empty() || !Row.Representative.is_empty() {
					return Err(format!("extra preset row {} must not carry a base or representative route", Row.Name));
				}

				if Extras.contains(&Row.Name) {
					return Err(format!("duplicate extra preset row {}", Row.Name));
				}

				Extras.push(Row.Name);
			},
		}
	}

	Ok(())
}

use super::Routes::{Axes, PolicyKind};
