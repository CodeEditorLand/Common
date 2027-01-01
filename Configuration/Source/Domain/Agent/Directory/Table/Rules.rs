//! # Agent::Directory::Table::Rules: The safeguard rules, keyed by the upstream family and source member

/// The safeguard rules, keyed by the upstream family and source member.
pub const Const: &[super::super::Type::Rule::TypeRuleRow] = &[
	super::super::Type::Rule::TypeRuleRow {
		Family: super::super::Toggle::Family_Agents::Const,

		Source: "ClaudePersonal",

		Create: true,

		Toggle: super::super::Toggle::Toggle_Claude::Const,
	},
	super::super::Type::Rule::TypeRuleRow {
		Family: super::super::Toggle::Family_Agents::Const,

		Source: "CopilotPersonal",

		Create: true,

		Toggle: super::super::Toggle::Toggle_Copilot::Const,
	},
];
