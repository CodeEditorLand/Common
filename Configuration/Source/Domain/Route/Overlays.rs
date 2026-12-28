//! # Route::Overlays: overlay names and implied routes

/// Existing `.env.Land.*` overlays: route implication (`Some` preset) or
/// `None` when the overlay only tunes tiers/runtime and leaves the route alone.
///
/// The one authored table: Mountain's route lookups import it directly, Vine's
/// `Route::Table::Overlays` and Water's
/// `Policy::Surface::RouteRecord::Constants::Overlays` re-export it; Maintain's
/// `Build::Resolution::Route::Parse` reads this file.
pub const Const:[(&str, Option<&str>); 13] = [
	("Bundled", Some("Bundled")),

	("Diagnostics", None),

	("Extensions", None),

	("Full", None),

	("Node", None),

	("NodeFirst", None),

	("PostHog", None),

	("Production", None),

	("Production.Node", None),

	("Production.Shim", None),

	("RustOnly", None),

	("Shim", None),

	("Telemetry", None),
];
