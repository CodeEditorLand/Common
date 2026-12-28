//! # IPC::TypeScriptRegistry::Compare::Outcome: the result of comparing a declaration against a mirror

/// The result of comparing a declaration against a mirror.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Enum {

	/// Every variant and its wire string agree.
	Agree,

	/// The mirror was read and disagrees.
	Drift(Drift),

	/// The mirror could not be read. This is not agreement: a build that never
	/// saw the consumer cannot claim the cross-language check passed.
	NotEvaluated { Reason:String },
}

use super::Drift::Struct as Drift;
