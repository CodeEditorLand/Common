//! # FeatureAvailability::Resolve: pure runtime resolution of one feature
//!
//! ## Contract
//!
//! - `Fn(Declared, Enabled, ReactorFeature, NonReactorFeature, Compiled)`
//!   returns a `Resolution` naming the runtime `State`, the snapshot's
//!   `Declared` state, whether the reactor and non-reactor gates are compiled,
//!   and whether the feature degraded from a declared reactor slice.
//! - Resolution rules (one owner for Reactor vs non-Reactor reporting):
//!   - a disabled feature or a declared `Unavailable` state resolves
//!     `Unavailable`;
//!   - a compiled `ReactorFeature` resolves `Reactor` (the reactor slice is
//!     active even when a non-reactor profile snapshot declared another state);
//!   - a declared `Reactor` whose gate is not compiled resolves `Degraded` when
//!     the non-reactor path is present (`NonReactorFeature` empty or compiled)
//!     and `Unavailable` otherwise, setting `Degraded` so callers emit a
//!     fallback/degradation counter and warning;
//!   - any other declared state is kept when its non-reactor gate is empty or
//!     compiled, and resolves `Unavailable` when that gate is absent.
//! - An empty gate name means "no gate": `ReactorFeature == ""` is never
//!   compiled; `NonReactorFeature == ""` is always present.
//!
//! ## Limits
//!
//! - Pure: `Compiled` is injected, so the same rules are tested against
//!   synthetic gates and run in production over the generated manifest's
//!   `Compiled` function.

/// The runtime resolution of one feature row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolution {
	/// Runtime availability state.
	pub State: Availability,

	/// Availability declared by the profile snapshot.
	pub Declared: Availability,

	/// Whether the reactor Cargo gate is compiled into this build.
	pub ReactorCompiled: bool,

	/// Whether the non-reactor path is present (empty gate or compiled).
	pub NonReactorCompiled: bool,

	/// Whether the feature degraded from a declared reactor slice to the
	/// non-reactor path.
	pub Degraded: bool,
}

/// Resolves the runtime state for one feature from its declared snapshot state
/// and compiled Cargo gates.
pub fn Fn(
	Declared: Availability,

	Enabled: bool,

	ReactorFeature: &str,

	NonReactorFeature: &str,

	Compiled: &dyn Fn(&str) -> bool,
) -> Resolution {
	let ReactorCompiled =
		!ReactorFeature.is_empty() && Compiled(ReactorFeature);

	let NonReactorCompiled =
		NonReactorFeature.is_empty() || Compiled(NonReactorFeature);

	if !Enabled || Declared == Availability::Unavailable {
		return Resolution {
			State: Availability::Unavailable,

			Declared,

			ReactorCompiled,

			NonReactorCompiled,

			Degraded: false,
		};
	}

	if ReactorCompiled {
		return Resolution {
			State: Availability::Reactor,

			Declared,

			ReactorCompiled,

			NonReactorCompiled,

			Degraded: false,
		};
	}

	if Declared == Availability::Reactor {
		let State = match NonReactorCompiled {
			true => Availability::Degraded,

			false => Availability::Unavailable,
		};

		return Resolution {
			State,

			Declared,

			ReactorCompiled,

			NonReactorCompiled,

			Degraded: State == Availability::Degraded,
		};
	}

	if !NonReactorCompiled {
		return Resolution {
			State: Availability::Unavailable,

			Declared,

			ReactorCompiled,

			NonReactorCompiled,

			Degraded: false,
		};
	}

	Resolution {
		State: Declared,

		Declared,

		ReactorCompiled,

		NonReactorCompiled,

		Degraded: false,
	}
}

use super::Availability::Availability;
