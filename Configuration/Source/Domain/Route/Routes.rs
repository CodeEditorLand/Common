//! # Route::Routes: the one authored numbered-route, variant, named-route and preset table
//!
//! ## Contract
//!
//! - `Const::Const: [Descriptor::Struct; 52]`: the 50 numbered routes `R1`-`R50`
//!   plus the two `R24` variants (`R24-NodeBridge`, `R24-RustParent`), each with
//!   its five dimensions (`Shell`, `Workbench`, `ExtensionHost`, `Transport`,
//!   `Compile`), typed `Axes::Struct`, closed `PolicyKind::Enum`, lifecycle
//!   `Status`, `Title` and `Notes`; `R44`-`R50` are the exact-dimension routes
//!   for the `IPC`, `Sky`, `SkyVinegRPCWeb`, `VinegRPC`, `VinegRPCWeb`,
//!   `BundledVinegRPCWeb` and `WorkerVinegRPCWeb` presets.
//! - `Named_Rows::Const: [Presets::Row::Struct; 35]`: the 23 route presets and 12
//!   route aliases, derived from the unified `Presets::Rows::Const` table in
//!   `Rows::Fn()` order.
//! - `Extra_Presets::Const: [Presets::Row::Struct; 2]`: the two Wind presets
//!   `Legacy` and `Offline`, derived from `Presets::Rows::Const`;
//!   `All_Presets::Fn()` returns the 25 presets in name order and
//!   `Preset_Shape::Fn` resolves one.
//! - `Find::Fn`, `Find_Named::Fn`, `Find_Extra_Preset::Fn`, `Policy_Of::Fn`,
//!   `Preset_Shape::Fn`, `All_Presets::Fn`, `Shape_Of::Fn`, `Rows::Fn` and
//!   `Validate::Fn` are the one accessor surface; `Rows::Fn()` returns the 87
//!   `(Name, Policy)` rows in canonical order.
//! - `MUST` keep this module the single authored owner of the numbered-route
//!   shapes/policies/axes, while `Presets::Rows::Const` authors every preset,
//!   alias and extra preset row: Vine `Route::Table::Routes`, Cocoon
//!   `RoutePolicies`, Wind `RouteCatalog`/`RoutePresets`, Water
//!   `RouteRecord::Named_Rows` and Maintain's route fallbacks derive from or
//!   re-export these tables instead of maintaining parallel literals.
//!
//! ## Limits
//!
//! - Data and pure accessors only: route resolution, validation and security
//!   enforcement stay in Mountain, Vine, Cocoon and Wind.

// Closed route policy label family.
Carrier::Define_Closed_Module!(
	PolicyKind,
	Default = Disabled,
	Disabled,
	Loopback,
	Bridge,
	Remote
);

/// Typed route axes beyond the five dimensions (multi-host/window/workspace and
/// offline).
pub mod Axes;

/// One numbered route row: dimensions, typed axes, closed policy, lifecycle
/// status, title and notes.
pub mod Descriptor;

/// The 52 numbered route rows: `R1`-`R50` plus the two `R24` variants.
pub mod Const;

/// The 35 named route rows (23 route presets plus 12 route aliases), derived
/// from the unified `Presets::Rows::Const` table in `Routes::Rows::Fn()` order.
pub mod Named_Rows;

/// The two extra presets `Legacy` and `Offline`, derived from `Presets::Rows::Const`.
pub mod Extra_Presets;

/// The representative Wind route id for each of the 23 route presets, derived
/// from `Presets::Rows::Const`.
pub mod Representative;

/// One resolved route shape row.
pub mod Shape;

/// One resolved preset row (name, dimensions and axes).
pub mod PresetRow;

/// Finds one numbered route or `R24` variant row by identity.
pub mod Find;

/// Finds one named route row (preset or alias) by name.
pub mod Find_Named;

/// Finds one extra preset row (`Legacy`, `Offline`) by name.
pub mod Find_Extra_Preset;

/// Closed route policy for one numbered route, variant, preset or alias.
pub mod Policy_Of;

/// Resolved preset dimensions and axes for one preset name.
pub mod Preset_Shape;

/// All 25 route presets in name order.
pub mod All_Presets;

/// Resolved dimensions for one numbered route, variant, preset or alias.
pub mod Shape_Of;

/// The representative Wind route id for one preset; unknown names fall back to `R3`.
pub mod Representative_Of;

/// Every route row `(Name, Policy)` in canonical order.
pub mod Rows;

/// Validates the canonical route table.
pub mod Validate;
