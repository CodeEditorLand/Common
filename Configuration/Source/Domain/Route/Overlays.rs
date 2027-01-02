//! # Route::Overlays: overlay names, implied routes and flavor/tier deltas

/// One `.env.Land.*` overlay row: name, implied route preset (`None` when the
/// overlay only tunes tiers/runtime) and the flavor/tier delta Wind projects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overlay {
	/// Overlay name (`.env.Land.<Name>` suffix).
	pub Name: &'static str,

	/// Implied route preset, or `None` when the overlay leaves the route
	/// unchanged.
	pub Preset: Option<&'static str>,

	/// Flavor names the overlay activates.
	pub Flavor: &'static [&'static str],

	/// Product flavor code override; empty when the overlay keeps the default.
	pub ProductFlavor: &'static str,

	/// Tier deltas applied by the overlay (tier name, tier value).
	pub Tiers: &'static [(&'static str, &'static str)],
}

/// Existing `.env.Land.*` overlays: route implication (`Some` preset) or
/// `None` when the overlay only tunes tiers/runtime and leaves the route alone,
/// plus the flavor/tier delta each overlay applies (18 rows; includes the
/// `Reactor` overlay whose `.env.Land.Reactor` file sets `ReactorBackend`).
///
/// The one authored table: Mountain's route lookups import it directly, Vine's
/// `Route::Table::Overlays` re-exports it, Maintain's
/// `Build::Resolution::Route::Parse` and
/// `Derive::Transport::Extract::Entry::CommonRoute` read it directly, and Wind's
/// and Cocoon's `Overlays.ts` projections are rendered from it.
pub const Const: [Overlay; 18] = [
	Overlay {
		Name: "Bundled",

		Preset: Some("Bundled"),

		Flavor: &["Bundled"],

		ProductFlavor: "",

		Tiers: &[("Shim", "None")],
	},
	Overlay {
		Name: "Diagnostics",

		Preset: None,

		Flavor: &["Diagnostics"],

		ProductFlavor: "",

		Tiers: &[],
	},
	Overlay {
		Name: "Extensions",

		Preset: None,

		Flavor: &["Extensions"],

		ProductFlavor: "",

		Tiers: &[],
	},
	Overlay {
		Name: "Full",

		Preset: None,

		Flavor: &["Full"],

		ProductFlavor: "IFTNMMMMMM",

		Tiers: &[
			("Auth", "Mountain"),
			("Debug", "Mountain"),
			("Encryption", "Mountain"),
			("IPC", "NodeDeferred"),
			("LanguageFeatures", "Mountain"),
			("Model", "Mountain"),
			("NativeHost", "Mountain"),
			("OutputChannel", "Mountain"),
			("SCM", "Mountain"),
			("Search", "Mountain"),
			("Storage", "Mountain"),
			("Tasks", "Node"),
			("Terminal", "Mountain"),
			("TreeView", "Mountain"),
			("WebSocket", "Mist"),
		],
	},
	Overlay {
		Name: "Node",

		Preset: None,

		Flavor: &["Node"],

		ProductFlavor: "",

		Tiers: &[],
	},
	Overlay {
		Name: "NodeFirst",

		Preset: None,

		Flavor: &["NodeFirst"],

		ProductFlavor: "INTNNNNNNN",

		Tiers: &[
			("Auth", "Mountain"),
			("Debug", "Node"),
			("Encryption", "Node"),
			("IPC", "Node"),
			("LanguageFeatures", "Node"),
			("Model", "Node"),
			("NativeHost", "Mountain"),
			("OutputChannel", "Node"),
			("SCM", "Node"),
			("Search", "Node"),
			("Storage", "Node"),
			("Tasks", "Node"),
			("Terminal", "Node"),
			("TreeView", "Node"),
			("WebSocket", "Disabled"),
		],
	},
	Overlay {
		Name: "PostHog",

		Preset: None,

		Flavor: &["PostHog"],

		ProductFlavor: "",

		Tiers: &[],
	},
	Overlay {
		Name: "Production",

		Preset: None,

		Flavor: &["Production"],

		ProductFlavor: "",

		Tiers: &[("IPC", "Mountain")],
	},
	Overlay {
		Name: "Production.Bundled",

		Preset: None,

		Flavor: &["Production.Bundled"],

		ProductFlavor: "",

		Tiers: &[],
	},
	Overlay {
		Name: "Production.Diagnostics",

		Preset: None,

		Flavor: &["Production.Diagnostics"],

		ProductFlavor: "",

		Tiers: &[],
	},
	Overlay {
		Name: "Production.Extensions",

		Preset: None,

		Flavor: &["Production.Extensions"],

		ProductFlavor: "",

		Tiers: &[],
	},
	Overlay {
		Name: "Production.Node",

		Preset: None,

		Flavor: &["Production.Node"],

		ProductFlavor: "",

		Tiers: &[],
	},
	Overlay {
		Name: "Production.Shim",

		Preset: None,

		Flavor: &["Production.Shim"],

		ProductFlavor: "",

		Tiers: &[("Shim", "Proxy")],
	},
	Overlay {
		Name: "Production.Telemetry",

		Preset: None,

		Flavor: &["Production.Telemetry"],

		ProductFlavor: "",

		Tiers: &[],
	},
	Overlay {
		Name: "Reactor",

		Preset: None,

		Flavor: &["Reactor"],

		ProductFlavor: "",

		Tiers: &[],
	},
	Overlay {
		Name: "RustOnly",

		Preset: None,

		Flavor: &["RustOnly"],

		ProductFlavor: "IWTAMMMMMM",

		Tiers: &[
			("Auth", "Mountain"),
			("Debug", "Mountain"),
			("Encryption", "Mountain"),
			("IPC", "Mountain"),
			("LanguageFeatures", "Mountain"),
			("Model", "Mountain"),
			("NativeHost", "Mountain"),
			("OutputChannel", "Mountain"),
			("SCM", "Mountain"),
			("Search", "Mountain"),
			("Storage", "Mountain"),
			("Tasks", "Mountain"),
			("Terminal", "Mountain"),
			("TreeView", "Mountain"),
			("WebSocket", "Disabled"),
		],
	},
	Overlay {
		Name: "Shim",

		Preset: None,

		Flavor: &["Shim"],

		ProductFlavor: "IWTNMMMMMMS",

		Tiers: &[("Shim", "Proxy")],
	},
	Overlay {
		Name: "Telemetry",

		Preset: None,

		Flavor: &["Telemetry"],

		ProductFlavor: "",

		Tiers: &[],
	},
];

/// Finds one overlay row by name.
pub fn Find(Name: &str) -> Option<&'static Overlay> {
	Const.iter().find(|Each| Each.Name == Name)
}

/// Validates the overlay table: unique names, non-empty flavor, known implied
/// presets.
pub fn Validate() -> Result<(), String> {
	for (Index, Row) in Const.iter().enumerate() {
		if Row.Name.is_empty() || Row.Flavor.is_empty() {
			return Err(format!(
				"overlay row {Index} has an empty name or flavor"
			));
		}

		if Const.iter().skip(Index + 1).any(|Each| Each.Name == Row.Name) {
			return Err(format!("duplicate overlay {}", Row.Name));
		}

		if let Some(Preset) = Row.Preset {
			if super::Routes::Preset_Shape::Fn(Preset).is_none() {
				return Err(format!(
					"overlay {} implies unknown preset {Preset}",
					Row.Name
				));
			}
		}
	}

	Ok(())
}
