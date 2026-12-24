//! # Agent::Directory::tests: tests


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

	/// Every rule names a family and a source.
	#[test]
	fn RulesAreComplete() {
		assert!(
			Rules
				.iter()
				.all(|Each| !Each.Family.is_empty() && !Each.Source.is_empty())
		);
	}

use super::Policy::Create::Fn as Create;

use super::Policy::Enabled::Fn as Enabled;

use super::Table::Rules::Const as Rules;
