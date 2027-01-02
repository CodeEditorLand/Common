//! # RouteShell::Table: the one authored Sky shell-variant table
//!
//! ## Contract
//!
//! - `Const: [Shell; 10]`: every Sky shell variant with its route URL `Page`,
//!   representative `RouteID`, served `Routes`, `Boot` flag, bundled `PackName`
//!   (empty when absent), the five `MappingRow` dimensions Wind's
//!   `ShellVariants.ts` projects (`Compile`, `ExtensionHost`, `Shell`,
//!   `Transport`, `Workbench`), and the build shell shape: `Workbench_Flag`
//!   (the `Browser`/`BrowserProxy`/`Electron`/`Mountain` env flag),
//!   `Workbench_Entry` (the Sky workbench entry file) and `Shell_Page` (the Sky
//!   shell page file).
//! - `Find(Name)`: the one lookup by variant name; `Fallback()` projects the
//!   `(Variant, RouteID)` pairs consumed by Maintain's route fallback;
//!   `Workbench_Flag_Of`, `Workbench_Entry_Of` and `Shell_Page_Of` resolve one
//!   shell's build shape with the Mountain defaults for an unknown shell.
//! - `MUST` keep this table the single authored owner of the shell mapping:
//!   Sky's generated `ShellTable.ts`, Wind's generated `ShellVariants.ts`,
//!   Rest's `Upstream::RouteShell` fact rows and Maintain's route fallback,
//!   shell page, workbench entry and shell flag application derive from it
//!   instead of parsing or mirroring TypeScript.
//!
//! ## Limits
//!
//! - Data and pure accessors only; route resolution stays in Sky and Mountain.

/// One Sky shell variant row mapped onto Wind's route catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shell {
	/// Shell variant name (`Browser`, `Bundled/Workbench`, ...).
	pub Variant: &'static str,

	/// Route URL the shell page is served at.
	pub Page: &'static str,

	/// Representative Wind route id (`R1`..`R50`).
	pub RouteID: &'static str,

	/// Every Wind route id the shell serves, in declaration order.
	pub Routes: &'static [&'static str],

	/// Whether the page is a bundled route.
	pub Boot: bool,

	/// Bundled pack name (`browser`, `electron`, `sessions`, `workbench`);
	/// empty when absent.
	pub PackName: &'static str,

	/// Rest/Sky compile flavours of the shell variant mapping row.
	pub Compile: &'static [&'static str],

	/// Extension-host dimension of the shell variant mapping row.
	pub ExtensionHost: &'static str,

	/// Shell dimension of the shell variant mapping row.
	pub Shell: &'static str,

	/// Transport dimension of the shell variant mapping row.
	pub Transport: &'static str,

	/// Workbench dimension of the shell variant mapping row.
	pub Workbench: &'static str,

	/// Workbench env flag (`Browser`, `BrowserProxy`, `Electron` or
	/// `Mountain`).
	pub Workbench_Flag: &'static str,

	/// Sky workbench entry file the shell compiles.
	pub Workbench_Entry: &'static str,

	/// Sky shell page file the shell emits.
	pub Shell_Page: &'static str,
}

/// Every Sky shell variant in canonical (variant-name) order.
pub const Const: [Shell; 10] = [
	Shell {
		Variant: "Browser",

		Page: "/Browser",

		RouteID: "R1",

		Routes: &["R1", "R15", "R18", "R23", "R40"],

		Boot: false,

		PackName: "",

		Compile: &["Static", "ExtensionHost"],

		ExtensionHost: "CocoonNode",

		Shell: "Browser",

		Transport: "None",

		Workbench: "Sky",

		Workbench_Flag: "Browser",

		Workbench_Entry: "Element/Sky/Source/Workbench/Browser.astro",

		Shell_Page: "Element/Sky/Source/Shell/Browser.astro",
	},
	Shell {
		Variant: "BrowserProxy",

		Page: "/BrowserProxy",

		RouteID: "R8",

		Routes: &["R8"],

		Boot: false,

		PackName: "",

		Compile: &["Static", "ExtensionHost"],

		ExtensionHost: "CocoonNode",

		Shell: "Browser",

		Transport: "None",

		Workbench: "Sky",

		Workbench_Flag: "BrowserProxy",

		Workbench_Entry: "Element/Sky/Source/Workbench/BrowserProxy/Layout.astro",

		Shell_Page: "Element/Sky/Source/Shell/BrowserProxy.astro",
	},
	Shell {
		Variant: "Bundled/Browser",

		Page: "/Bundled/Browser",

		RouteID: "R40",

		Routes: &["R18", "R23", "R40"],

		Boot: true,

		PackName: "browser",

		Compile: &["Static", "ExtensionHost"],

		ExtensionHost: "CocoonNode",

		Shell: "Browser",

		Transport: "None",

		Workbench: "Bundled",

		Workbench_Flag: "Browser",

		Workbench_Entry: "Element/Sky/Source/Workbench/Bundled/Browser/Entry.ts",

		Shell_Page: "Element/Sky/Source/Shell/Bundled/Browser.astro",
	},
	Shell {
		Variant: "Bundled/Electron",

		Page: "/Bundled/Electron",

		RouteID: "R7",

		Routes: &["R7"],

		Boot: true,

		PackName: "electron",

		Compile: &["Static", "ExtensionHost"],

		ExtensionHost: "CocoonNode",

		Shell: "Electron",

		Transport: "ElectronIPC",

		Workbench: "Bundled",

		Workbench_Flag: "Electron",

		Workbench_Entry: "Element/Sky/Source/Workbench/Bundled/Electron/Entry.ts",

		Shell_Page: "Element/Sky/Source/Shell/Bundled/Electron.astro",
	},
	Shell {
		Variant: "Bundled/Sessions",

		Page: "/Bundled/Sessions",

		RouteID: "R40",

		Routes: &["R40"],

		Boot: true,

		PackName: "sessions",

		Compile: &["Static"],

		ExtensionHost: "None",

		Shell: "Browser",

		Transport: "None",

		Workbench: "Bundled",

		Workbench_Flag: "Browser",

		Workbench_Entry: "Element/Sky/Source/Workbench/Bundled/Sessions/Entry.ts",

		Shell_Page: "Element/Sky/Source/Shell/Bundled/Sessions.astro",
	},
	Shell {
		Variant: "Bundled/Workbench",

		Page: "/Bundled/Workbench",

		RouteID: "R30",

		Routes: &["R5", "R14", "R30", "R31", "R32", "R39"],

		Boot: true,

		PackName: "workbench",

		Compile: &["Static", "ExtensionHost"],

		ExtensionHost: "CocoonNode",

		Shell: "Tauri",

		Transport: "TauriChannel",

		Workbench: "Bundled",

		Workbench_Flag: "Mountain",

		Workbench_Entry: "Element/Sky/Source/Workbench/Bundled/Workbench/Entry.ts",

		Shell_Page: "Element/Sky/Source/Shell/Bundled/Workbench.astro",
	},
	Shell {
		Variant: "Electron",

		Page: "/Electron",

		RouteID: "R7",

		Routes: &["R7"],

		Boot: false,

		PackName: "",

		Compile: &["Static", "ExtensionHost"],

		ExtensionHost: "CocoonNode",

		Shell: "Electron",

		Transport: "ElectronIPC",

		Workbench: "Sky",

		Workbench_Flag: "Electron",

		Workbench_Entry: "Element/Sky/Source/Workbench/Electron/Layout.astro",

		Shell_Page: "Element/Sky/Source/Shell/Electron.astro",
	},
	Shell {
		Variant: "Mountain",

		Page: "/Mountain",

		RouteID: "R3",

		Routes: &[
			"R2", "R3", "R4", "R5", "R6", "R9", "R10", "R11", "R12", "R14",
			"R16", "R17", "R19", "R20", "R21", "R22", "R24", "R25", "R26",
			"R27", "R28", "R29", "R30", "R31", "R32", "R35", "R36", "R37",
			"R38", "R39", "R41", "R42", "R43", "R44", "R45", "R46", "R47",
			"R48", "R49", "R50",
		],

		Boot: false,

		PackName: "",

		Compile: &["Static", "ExtensionHost"],

		ExtensionHost: "CocoonNode",

		Shell: "Tauri",

		Transport: "TauriChannel",

		Workbench: "Sky",

		Workbench_Flag: "Mountain",

		Workbench_Entry: "Element/Sky/Source/Workbench/Mountain.astro",

		Shell_Page: "Element/Sky/Source/Shell/Mountain.astro",
	},
	Shell {
		Variant: "Mountain/WebviewHost",

		Page: "/Mountain/WebviewHost",

		RouteID: "R35",

		Routes: &["R35", "R36", "R37"],

		Boot: false,

		PackName: "",

		Compile: &["Static", "ExtensionHost"],

		ExtensionHost: "CocoonNode",

		Shell: "Tauri",

		Transport: "TauriChannel",

		Workbench: "Sky",

		Workbench_Flag: "Mountain",

		Workbench_Entry: "Element/Sky/Source/Shell/Mountain/WebviewHost.astro",

		Shell_Page: "Element/Sky/Source/Shell/Mountain/WebviewHost.astro",
	},
	Shell {
		Variant: "Node",

		Page: "/Node",

		RouteID: "R33",

		Routes: &["R13", "R33", "R34"],

		Boot: false,

		PackName: "",

		Compile: &["Static"],

		ExtensionHost: "None",

		Shell: "Node",

		Transport: "None",

		Workbench: "Sky",

		Workbench_Flag: "Browser",

		Workbench_Entry: "Element/Sky/Source/Workbench/Default.astro",

		Shell_Page: "Element/Sky/Source/Shell/Node.astro",
	},
];

/// Finds one shell variant row by name.
pub fn Find(Name: &str) -> Option<&'static Shell> {
	Const.iter().find(|Each| Each.Variant == Name)
}

/// The `(Variant, RouteID)` fallback pairs in canonical order.
pub fn Fallback() -> Vec<(&'static str, &'static str)> {
	Const.iter().map(|Each| (Each.Variant, Each.RouteID)).collect()
}

/// The workbench env flag of one shell variant; unknown shells use `Mountain`.
pub fn Workbench_Flag_Of(Name: &str) -> &'static str {
	Find(Name).map(|Each| Each.Workbench_Flag).unwrap_or("Mountain")
}

/// The Sky workbench entry file of one shell variant; unknown shells use the
/// Mountain entry.
pub fn Workbench_Entry_Of(Name: &str) -> &'static str {
	Find(Name)
		.map(|Each| Each.Workbench_Entry)
		.unwrap_or("Element/Sky/Source/Workbench/Mountain.astro")
}

/// The Sky shell page file of one shell variant; unknown shells use the
/// Mountain page.
pub fn Shell_Page_Of(Name: &str) -> &'static str {
	Find(Name)
		.map(|Each| Each.Shell_Page)
		.unwrap_or("Element/Sky/Source/Shell/Mountain.astro")
}

/// Validates the shell table: unique variants, non-empty
/// page/route/dimensions/build shape, known routes.
pub fn Validate() -> Result<(), String> {
	for (Index, Row) in Const.iter().enumerate() {
		if Row.Variant.is_empty()
			|| Row.Page.is_empty()
			|| Row.RouteID.is_empty()
			|| Row.Routes.is_empty()
			|| Row.Compile.is_empty()
			|| Row.ExtensionHost.is_empty()
			|| Row.Shell.is_empty()
			|| Row.Transport.is_empty()
			|| Row.Workbench.is_empty()
			|| Row.Workbench_Flag.is_empty()
			|| Row.Workbench_Entry.is_empty()
			|| Row.Shell_Page.is_empty()
		{
			return Err(format!("shell row {} has an empty field", Index));
		}

		if Const.iter().skip(Index + 1).any(|Each| Each.Variant == Row.Variant)
		{
			return Err(format!("duplicate shell variant {}", Row.Variant));
		}

		if super::super::Route::Routes::Find::Fn(Row.RouteID).is_none() {
			return Err(format!(
				"shell {} names unknown route {}",
				Row.Variant, Row.RouteID
			));
		}

		for Served in Row.Routes {
			if super::super::Route::Routes::Find::Fn(Served).is_none() {
				return Err(format!(
					"shell {} serves unknown route {Served}",
					Row.Variant
				));
			}
		}

		for Atom in Row.Compile {
			if super::super::Route::Dimension::Compile::Enum::From_Str(Atom)
				.is_none()
			{
				return Err(format!(
					"shell {} has unknown compile atom {Atom}",
					Row.Variant
				));
			}
		}
	}

	Ok(())
}
