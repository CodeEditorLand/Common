//! # Route::Project: render the canonical route TypeScript projections
//!
//! ## Contract
//!
//! - `RoutePolicies::Fn() -> String`: renders Cocoon's
//!   `Element/Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts` as
//!   canonical `Container<RouteRowKind>` rows (`NoticeID + Body + Origin/Rule
//!   slots`, `RoutePolicyRows`, flat `RoutePolicies` codec map) from
//!   `Routes::Rows::Fn()`: the 52 numbered rows then the 35 named rows, each
//!   mapped from the closed `PolicyKind` to its policy module binding.
//! - `RouteCatalog::Fn() -> String`: renders Wind's
//!   `Element/Wind/Source/Configuration/RouteCatalog/Value/RouteCatalog.ts`
//!   as canonical `Container<RouteRowKind>` rows (`RouteCatalogRows`, flat
//!   `RouteCatalog` codec map) from the 50 numbered `Routes::Const::Const` rows
//!   (the two `R24` variants are not catalog entries): `ID`, `Notes`, `Shape`,
//!   optional `Axes`, `Status` and `Title`, sorted by route identity.
//! - `RoutePresets::Fn() -> String`: renders Wind's
//!   `Element/Wind/Source/Configuration/Route/Value/RoutePresets.ts` as
//!   canonical `Container<RouteRowKind>` rows (`RoutePresetRows`, flat
//!   `RoutePresets` codec map) from `Routes::All_Presets::Fn()` (the 23
//!   `Presets::Const::Const` rows plus the two `Extra_Presets`), sorted by
//!   preset name, with optional `Axes`.
//! - `Profiles::Fn() -> String`: renders Wind's
//!   `Element/Wind/Source/Configuration/Route/Value/Profiles.ts` as canonical
//!   `Container<RouteRowKind>` rows (`ProfileRows`, flat `Profiles` codec map)
//!   from `Profiles::Const` through `Routes::Preset_Shape::Fn`.
//! - `ProfileRoutes::Fn() -> String`: renders Wind's
//!   `Element/Wind/Source/Configuration/Route/Value/ProfileRoutes.ts` as
//!   canonical `Container<RouteRowKind>` rows (`ProfileRouteRows`, flat
//!   `ProfileRoutes` codec map) from `Profiles::Const` through
//!   `Routes::Representative_Of::Fn`.
//! - `Overlays::Fn() -> String`: renders Wind's overlay -> `Flavor` /
//!   `ProductFlavor` / `Tiers` delta projection as canonical
//!   `Container<RouteRowKind>` rows (`OverlayRows`, flat `Overlays` codec map)
//!   from `Overlays::Const`.
//! - `Dimension_TypeScript::Fn(Name) -> Option<String>`: renders one Wind route
//!   dimension value union from the closed route dimension enums (`Shell`,
//!   `Workbench`, `ExtensionHost`, `Transport` and `Compile`).
//! - `ProfilePresets::Fn() -> String`: renders Cocoon's
//!   `Element/Cocoon/Source/Configuration/Route/Value/ProfilePresets.ts` as
//!   canonical `Container<RouteRowKind>` rows (`ProfilePresetRows`, flat
//!   `ProfilePresets` codec map) from `Profiles::Const`: Body `Profile` and
//!   `Preset`.
//! - `CocoonOverlays::Fn() -> String`: renders Cocoon's
//!   `Element/Cocoon/Source/Configuration/Route/Value/Overlays.ts` as canonical
//!   `Container<RouteRowKind>` rows (`OverlayRows`, flat `Overlays` codec map)
//!   from `Overlays::Const`: Body `Name` and optional implied `Preset` (omitted
//!   for tier-only overlays).
//! - `MountainPresets::Fn() -> String`: renders Cocoon's
//!   `Element/Cocoon/Source/Configuration/Route/Value/MountainPresets.ts` as
//!   canonical `Container<RouteRowKind>` rows (`MountainPresetRows`, flat
//!   `MountainPresets` codec map) from the `Kind::Enum::Preset` rows of
//!   `Presets::Rows::Const`, sorted by name: Body `Compile`, `ExtensionHost`,
//!   `Name`, `Shell`, `Transport` and `Workbench`.
//! - Private helper leaves under `Support/Text` and `Support/Policy` own the
//!   escaping, header, origin, kind-block, compile-array, context-slot, axes,
//!   key and policy-rule helpers; they are visible only to this module tree.
//! - `MUST` derive every emitted row, policy, shape, axis, status, note,
//!   origin, NoticeID and slot from `Routes`, `Profiles` and `Overlays`; no
//!   second hand table.
//! - `MUST` emit deterministic bytes (pure `String` push order, no map
//!   iteration), the canonical `Container<RouteRowKind>` shape, LF line
//!   endings and escaping through `Quote::Fn`.
//!
//! ## Limits
//!
//! - Does not write files; the Maintain `CodegenRoute` generator writes them
//!   through the shared pre-render cache and `Hosted::File::Writes::WriteChanged`.
//! - Does not type-check TypeScript; Common's `tsc` does.

/// Renders Cocoon's `RoutePolicies.ts` projection.
pub mod RoutePolicies;

/// Renders Wind's `RouteCatalog.ts` projection.
pub mod RouteCatalog;

/// Renders Wind's `RoutePresets.ts` projection.
pub mod RoutePresets;

/// Renders one Wind route-dimension TypeScript union.
pub mod Dimension_TypeScript;

/// Renders Wind's `Profiles.ts` projection.
pub mod Profiles;

/// Renders Wind's `ProfileRoutes.ts` projection.
pub mod ProfileRoutes;

/// Renders Wind's `Overlays.ts` projection.
pub mod Overlays;

/// Renders Cocoon's `ProfilePresets.ts` projection.
pub mod ProfilePresets;

/// Renders Cocoon's `Overlays.ts` projection.
pub mod CocoonOverlays;

/// Renders Cocoon's `MountainPresets.ts` projection.
pub mod MountainPresets;

/// Private rendering helpers shared by the public projections.
mod Support;
