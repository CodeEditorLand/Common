//! # FeatureAvailability: typed runtime availability vocabulary and pure resolvers
//!
//! ## Contract
//!
//! - `Availability`: the canonical typed runtime availability state for one
//!   feature or capability: `Native`, `Reactor`, `Legacy`, `Echo`,
//!   `UpstreamShim`, `Extension`, `Cocoon`, `Unavailable`, `Degraded`. Its
//!   `Key()` spelling is the one serialized in the generated FeatureCore
//!   snapshot and runtime manifest, so Maintain's `FeatureCore::Model` and
//!   Mountain's runtime consumer share one vocabulary instead of two.
//! - `Resolve::Fn`: pure resolver from a snapshot feature's declared
//!   availability and compiled Cargo gates to the runtime `Resolution`
//!   (`State`, `Declared`, `ReactorCompiled`, `NonReactorCompiled`,
//!   `Degraded`). Reactor and non-reactor builds therefore report accurately: a
//!   compiled reactor gate reports `Reactor`; a declared reactor feature whose
//!   gate is absent and whose non-reactor path is present reports `Degraded`;
//!   an enabled feature with no compiled gate reports `Unavailable`.
//! - `SelectProfile::Fn`: pure selector that picks the generated profile
//!   snapshot matching the compiled build when no explicit profile override is
//!   set (all Cargo features compiled, largest set wins; a flavor hint breaks
//!   ties).
//!
//! ## Limits
//!
//! - Pure data and functions only: no environment reads, no I/O, no telemetry.
//!   Mountain's `FeatureAvailability` module owns the runtime wiring (manifest
//!   selection, DebugREPL form, OTel counters/spans and startup summary).
//! - `Availability::Parse` returns `None` for an unknown key; callers report
//!   the unknown key instead of guessing a state.

/// The canonical typed availability state for one feature or capability.
pub mod Availability;

/// Pure runtime resolution of one feature against compiled Cargo gates.
pub mod Resolve;

/// Pure selection of the generated profile snapshot matching a compiled build.
pub mod SelectProfile;

/// Container/Carrier projection of the availability vocabulary.
pub mod Projection;

#[cfg(test)]
mod Test;
