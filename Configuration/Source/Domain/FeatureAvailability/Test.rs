//! # FeatureAvailability::Test: opt-in unit tests for the shared vocabulary
//!
//! Run explicitly with `cargo test -p Common --lib FeatureAvailability`.

use super::{
	Availability::Availability,
	Resolve,
	SelectProfile::{self, Candidate},
};

fn CompiledFrom(Names:&'static [&'static str]) -> impl Fn(&str) -> bool {

	move |Name| Names.iter().any(|Each| *Each == Name)
}

#[test]
fn every_canonical_key_parses_back_to_its_state() {

	for State in Availability::ALL {
		assert_eq!(Availability::Parse(State.Key()), Some(*State));
	}

	assert_eq!(Availability::Parse("Native"), Some(Availability::Native));

	assert_eq!(Availability::Parse("Reactor"), Some(Availability::Reactor));

	assert_eq!(Availability::Parse("Legacy"), Some(Availability::Legacy));

	assert_eq!(Availability::Parse("Echo"), Some(Availability::Echo));

	assert_eq!(
		Availability::Parse("UpstreamShim"),

		Some(Availability::UpstreamShim)
	);

	assert_eq!(Availability::Parse("Extension"), Some(Availability::Extension));

	assert_eq!(Availability::Parse("Cocoon"), Some(Availability::Cocoon));

	assert_eq!(
		Availability::Parse("Unavailable"),

		Some(Availability::Unavailable)
	);

	assert_eq!(Availability::Parse("Degraded"), Some(Availability::Degraded));

	assert_eq!(Availability::Parse("native"), None);

	assert_eq!(Availability::Parse(""), None);
}

#[test]
fn a_compiled_reactor_gate_reports_reactor() {

	let Compiled = CompiledFrom(&["ReactorTerminal"]);

	let Result = Resolve::Fn(
		Availability::Reactor,

		true,

		"ReactorTerminal",

		"",

		&Compiled,
	);

	assert_eq!(Result.State, Availability::Reactor);

	assert_eq!(Result.Declared, Availability::Reactor);

	assert!(Result.ReactorCompiled);

	assert!(Result.NonReactorCompiled);

	assert!(!Result.Degraded);
}

#[test]
fn a_manual_reactor_gate_on_a_legacy_snapshot_still_reports_reactor() {

	let Compiled = CompiledFrom(&["ReactorTerminal"]);

	let Result = Resolve::Fn(
		Availability::Legacy,

		true,

		"ReactorTerminal",

		"",

		&Compiled,
	);

	assert_eq!(Result.State, Availability::Reactor);

	assert_eq!(Result.Declared, Availability::Legacy);

	assert!(!Result.Degraded);
}

#[test]
fn a_missing_reactor_gate_with_a_present_non_reactor_path_reports_degraded() {

	let Compiled = CompiledFrom(&[]);

	let Result = Resolve::Fn(
		Availability::Reactor,

		true,

		"ReactorTerminal",

		"",

		&Compiled,
	);

	assert_eq!(Result.State, Availability::Degraded);

	assert!(!Result.ReactorCompiled);

	assert!(Result.NonReactorCompiled);

	assert!(Result.Degraded);
}

#[test]
fn a_missing_reactor_gate_with_a_missing_non_reactor_gate_reports_unavailable()

{

	let Compiled = CompiledFrom(&[]);

	let Result = Resolve::Fn(
		Availability::Reactor,

		true,

		"ReactorTerminal",

		"RouteIPC",

		&Compiled,
	);

	assert_eq!(Result.State, Availability::Unavailable);

	assert!(!Result.Degraded);
}

#[test]
fn a_non_reactor_build_keeps_its_declared_state() {

	let Compiled = CompiledFrom(&["RouteIPC"]);

	for Declared in [
		Availability::Native,

		Availability::Legacy,

		Availability::Echo,

		Availability::UpstreamShim,
	] {
		let Result = Resolve::Fn(
			Declared,

			true,

			"ReactorTerminal",

			"RouteIPC",

			&Compiled,
		);

		assert_eq!(Result.State, Declared);

		assert!(!Result.ReactorCompiled);

		assert!(Result.NonReactorCompiled);

		assert!(!Result.Degraded);
	}
}

#[test]
fn an_enabled_feature_whose_gate_is_not_compiled_reports_unavailable() {

	let Compiled = CompiledFrom(&[]);

	let Result = Resolve::Fn(
		Availability::UpstreamShim,

		true,

		"",

		"RouteIPC",

		&Compiled,
	);

	assert_eq!(Result.State, Availability::Unavailable);

	assert!(!Result.Degraded);
}

#[test]
fn a_disabled_feature_reports_unavailable() {

	let Compiled = CompiledFrom(&["ReactorTerminal"]);

	let Result = Resolve::Fn(
		Availability::Reactor,

		false,

		"ReactorTerminal",

		"",

		&Compiled,
	);

	assert_eq!(Result.State, Availability::Unavailable);

	assert!(!Result.Degraded);
}

#[test]
fn a_declared_unavailable_feature_stays_unavailable() {

	let Compiled = CompiledFrom(&[]);

	assert_eq!(
		Resolve::Fn(
			Availability::Unavailable,

			true,

			"ReactorTerminal",

			"",

			&Compiled,
		)
		.State,

		Availability::Unavailable
	);
}

#[test]
fn select_profile_prefers_the_largest_fully_compiled_candidate() {

	let Candidates = [
		Candidate {
			Name:"debug",

			Flavor:"Debug",

			CargoFeatures:&["RouteWindow", "DevLog"],
		},

		Candidate {
			Name:"debug-reactor",

			Flavor:"Debug",

			CargoFeatures:&["RouteWindow", "DevLog", "ReactorTerminal"],
		},

		Candidate {
			Name:"release",

			Flavor:"Release",

			CargoFeatures:&["RouteWindow", "ReactorTerminal", "ReactorDebug"],
		},
	];

	let Compiled = CompiledFrom(&["RouteWindow", "DevLog", "ReactorTerminal"]);

	let Selection =
		SelectProfile::Fn(&Candidates, &Compiled, None).expect("a match");

	assert_eq!(Selection.Index, 1);

	assert!(Selection.Exact);

	assert!(!Selection.Ambiguous);
}

#[test]
fn select_profile_prefers_a_matching_flavor_hint() {

	let Candidates = [
		Candidate {
			Name:"debug",

			Flavor:"Debug",

			CargoFeatures:&["RouteWindow"],
		},

		Candidate {
			Name:"release",

			Flavor:"Release",

			CargoFeatures:&["RouteWindow"],
		},
	];

	let Compiled = CompiledFrom(&["RouteWindow"]);

	let Selection = SelectProfile::Fn(&Candidates, &Compiled, Some("Release"))
		.expect("a match");

	assert_eq!(Selection.Index, 1);

	assert!(!Selection.Ambiguous);
}

#[test]
fn select_profile_reports_ambiguous_ties() {

	let Candidates = [
		Candidate {
			Name:"debug",

			Flavor:"Debug",

			CargoFeatures:&["RouteWindow"],
		},

		Candidate {
			Name:"debug-bundled",

			Flavor:"Debug",

			CargoFeatures:&["RouteWindow"],
		},
	];

	let Compiled = CompiledFrom(&["RouteWindow"]);

	let Selection =
		SelectProfile::Fn(&Candidates, &Compiled, None).expect("a match");

	assert_eq!(Selection.Index, 0);

	assert!(Selection.Ambiguous);

	assert!(Selection.Exact);
}

#[test]
fn select_profile_falls_back_to_the_largest_compiled_intersection() {

	let Candidates = [
		Candidate {
			Name:"minimal",

			Flavor:"Debug",

			CargoFeatures:&["RouteWindow", "RouteCocoon"],
		},

		Candidate {
			Name:"full",

			Flavor:"Debug",

			CargoFeatures:&["RouteWindow", "RouteIPC", "RouteCocoon"],
		},
	];

	let Compiled = CompiledFrom(&["RouteWindow", "RouteIPC"]);

	let Selection =
		SelectProfile::Fn(&Candidates, &Compiled, None).expect("a match");

	assert_eq!(Selection.Index, 1);

	assert!(!Selection.Exact);

	assert!(!Selection.Ambiguous);
}

#[test]
fn select_profile_returns_none_for_an_empty_candidate_list() {

	assert_eq!(SelectProfile::Fn(&[], &CompiledFrom(&[]), None), None);
}
