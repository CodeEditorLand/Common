//! # IPC::Channel::Test::RustAndTypeScriptTablesAgree: the Rust channel table matches its TS mirror

use std::path::PathBuf;

use super::super::Support::{Aliases, Declared};
use crate::IPC::TypeScriptRegistry::Compare::Aliased::Fn as CompareAliased;
use crate::IPC::TypeScriptRegistry::Compare::Outcome::Enum as Outcome;

/// Guards against drift between this Rust enum and its TS mirror at
/// `Element/Wind/Source/IPC/Channel.ts`. Both files are hand-edited, so
/// the test reads the TS registry object and asserts the complete
/// variant-to-wire pairing, not merely that the two wire sets have the
/// same members: a swapped mapping has identical membership.
///
/// A standalone Common checkout has no Wind sibling. That is
/// `NotEvaluated`, never agreement - the cross-language check did not run.
#[test]
fn Fn() {
	match CompareAliased(
		&PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/IPC/Channel.ts"),
		&Declared::Fn(),
		Aliases::Const,
	) {
		Outcome::Agree => {},

		Outcome::NotEvaluated { Reason } => {
			println!("NotEvaluated: {Reason}");
		},

		Outcome::Drift(Drift) => {
			panic!(
				"Channel drift between Rust and TS:\n  only in Rust: \
				 {:?}\n  only in TS:   {:?}\n  mismatched:   {:?}",
				Drift.OnlyInRust, Drift.OnlyInTypeScript, Drift.Mismatched
			);
		},
	}
}
