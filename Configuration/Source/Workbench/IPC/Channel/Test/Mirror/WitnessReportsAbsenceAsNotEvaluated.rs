//! # IPC::Channel::Test::WitnessReportsAbsenceAsNotEvaluated: a mirror that was never read is NotEvaluated

/// A mirror that was never read is `NotEvaluated`, not `Agree`.
#[test]
fn Fn() {
	let Missing = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Wind/Source/IPC/ThisFileDoesNotExist.ts");

	match Compare(&Missing, &Declared::Fn()) {
		Outcome::NotEvaluated { Reason } => {
			assert!(Reason.contains("ThisFileDoesNotExist.ts"), "{Reason}");
		},

		Other => panic!("expected NotEvaluated, got {Other:?}"),
	}
}

use std::path::PathBuf;

use super::super::Support::Declared;
use crate::IPC::TypeScriptRegistry::Compare::Fn as Compare;
use crate::IPC::TypeScriptRegistry::Compare::Outcome::Enum as Outcome;
