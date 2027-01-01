//! # Agent::Directory::tests: policy row integrity and lookup behavior

/// A row with no toggle is always enabled.
#[test]
fn EmptyToggleIsEnabled() {

	assert!(Enabled(""));
}

/// The two personal agent sources are created; a workspace source is not.
#[test]
fn PersonalAgentsAreCreated() {

	assert_eq!(
		Create("DEFAULT_AGENT_SOURCE_FOLDERS", "ClaudePersonal"),

		(true, "AgentClaude")
	);

	assert_eq!(
		Create("DEFAULT_AGENT_SOURCE_FOLDERS", "CopilotPersonal"),

		(true, "AgentCopilot")
	);

	assert_eq!(
		Create("DEFAULT_AGENT_SOURCE_FOLDERS", "GitHubWorkspace"),

		(false, "")
	);
}

/// Every rule names a unique family/source pair and lookup returns its own
/// policy row; unknown pairs are refused by the fallback (L2, L5, L7).
#[test]
fn RulesAreCompleteAndLookupIsTotal() {

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	for Rule in Rules {
		assert!(!Rule.Family.is_empty() && !Rule.Source.is_empty());

		assert!(Seen.insert((Rule.Family, Rule.Source)), "duplicate rule");

		assert_eq!(
			Create(Rule.Family, Rule.Source),

			(Rule.Create, Rule.Toggle),

			"lookup must return the rule's own policy"
		);
	}

	assert_eq!(Create("UNKNOWN_FAMILY", "UnknownSource"), (false, ""));
}

use bbtree::unsync::BBTreeSet;

use super::{
	Policy::{Create::Fn as Create, Enabled::Fn as Enabled},
	Table::Rules::Const as Rules,
};
