//! # IPC::TypeScriptRegistry::Compare::Source: compare against TypeScript source already in hand

use super::Outcome::Enum as Outcome;

/// Compare one declaration table against TypeScript source already in hand.
pub(crate) fn Fn(
	Source:&str,

	Expected:&[(String, String)],
) -> Outcome {
	super::AliasedSource::Fn(Source, Expected, &[])
}
