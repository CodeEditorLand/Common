//! # Domain::Route::Gate: the one route feature-gate and preset feature policy
//!
//! ## Contract
//!
//! - `Route_Gates`: the five route gates in canonical order.
//! - `Selected(Shell, Workbench, Extension_Host, Transport, Gate)`: the one
//!   pure policy for whether a route gate is selected for one preset dimension
//!   set; `const` so compile-time profile invariants and runtime build-script
//!   fallbacks evaluate the same predicate.
//! - `Features_Of_Preset(Name)`: `None` or an empty name selects all five
//!   gates; a named preset resolves through the authored `Presets::Const::Const` table
//!   and selects only its gates; an unknown preset is `None`.
//! - `Feature_Active()` / `DevLog_Active()`: whether the running build script
//!   has `FeatureCore`, any route gate, or `DevLog` active.
//!
//! ## Limits
//!
//! - Pure policy over the authored preset table; it reads no files.

/// The five route gates in canonical order.
pub const Route_Gates: [&str; 5] =
	["RouteServer", "RouteWindow", "RouteEmbedded", "RouteIPC", "RouteCocoon"];

const fn Text_Equal(Left: &str, Right: &str) -> bool {
	let A = Left.as_bytes();

	let B = Right.as_bytes();

	if A.len() != B.len() {
		return false;
	}

	let mut Index = 0usize;

	while Index < A.len() {
		if A[Index] != B[Index] {
			return false;
		}

		Index += 1;
	}

	true
}

/// Whether one route gate is selected for the given preset dimensions.
pub const fn Selected(
	Shell: &str,

	Workbench: &str,

	Extension_Host: &str,

	Transport: &str,

	Gate: &str,
) -> bool {
	if Text_Equal(Gate, "RouteServer") {
		Text_Equal(Workbench, "Server")
	} else if Text_Equal(Gate, "RouteWindow") {
		Text_Equal(Shell, "Tauri") && !Text_Equal(Workbench, "None")
	} else if Text_Equal(Gate, "RouteEmbedded") {
		Text_Equal(Workbench, "Embedded")
	} else if Text_Equal(Gate, "RouteIPC") {
		(Text_Equal(Transport, "TauriChannel")
			|| Text_Equal(Transport, "TauriIPC"))
			&& !Text_Equal(Workbench, "Sky")
	} else if Text_Equal(Gate, "RouteCocoon") {
		Text_Equal(Extension_Host, "CocoonNode")
			|| Text_Equal(Extension_Host, "CocoonInProcess")
			|| Text_Equal(Transport, "VinegRPC")
			|| Text_Equal(Transport, "VinegRPCWeb")
	} else {
		false
	}
}

/// The route gates one preset activates; `None` when the preset name is
/// unknown.
pub fn Features_Of_Preset(Name: Option<&str>) -> Option<Vec<&'static str>> {
	let Some(Name) = Name.filter(|Each| !Each.trim().is_empty()) else {
		return Some(Route_Gates.to_vec());
	};

	let Row = super::Presets::Const::Const.iter().find(|Each| Each.Name == Name)?;

	let Shell = Row.Shell;

	let Workbench = Row.Workbench;

	let Extension_Host = Row.ExtensionHost;

	let Transport = Row.Transport;

	Some(
		Route_Gates
			.iter()
			.copied()
			.filter(|Gate| {
				Selected(Shell, Workbench, Extension_Host, Transport, Gate)
			})
			.collect(),
	)
}

/// Whether a real route Cargo feature is active for the running build script.
pub fn Feature_Active() -> bool {
	if Hosted::Environment::Read::String("CARGO_FEATURE_FEATURECORE").is_some()
	{
		return true;
	}

	Route_Gates.iter().any(|Feature| {
		Hosted::Environment::Read::String(&format!(
			"CARGO_FEATURE_{}",
			Feature.to_uppercase()
		))
		.is_some()
	})
}

/// Whether the real `DevLog` Cargo feature is active for the running build
/// script.
pub fn DevLog_Active() -> bool {
	Hosted::Environment::Read::String("CARGO_FEATURE_DEVLOG").is_some()
}
