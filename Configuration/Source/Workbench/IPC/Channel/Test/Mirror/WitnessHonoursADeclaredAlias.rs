//! # IPC::Channel::Test::WitnessHonoursADeclaredAlias: a declared alias is honoured, an undeclared one is drift

use super::super::Support::Aliases;
use crate::IPC::TypeScriptRegistry::Compare::AliasedSource::Fn as CompareAliasedSource;
use crate::IPC::TypeScriptRegistry::Compare::Outcome::Enum as Outcome;

/// A property rename that keeps the wire is not drift when the alias is
/// declared, and is drift when it is not.
#[test]
fn Fn() {
	let Fixture = include_str!("../Aliased.ts");

	let Expected = vec![(
		"LanguagesGetEncodedLanguageID".to_string(),
		"languages:getEncodedLanguageId".to_string(),
	)];

	assert_eq!(
		CompareAliasedSource(Fixture, &Expected, Aliases::Const),
		Outcome::Agree
	);

	match CompareAliasedSource(Fixture, &Expected, &[]) {
		Outcome::Drift(Drift) => {
			assert_eq!(
				Drift.OnlyInRust,
				vec!["LanguagesGetEncodedLanguageID"]
			);

			assert_eq!(
				Drift.OnlyInTypeScript,
				vec!["LanguagesGetEncodedLanguageId"]
			);
		},

		Other => panic!("expected undeclared-alias drift, got {Other:?}"),
	}
}
