//! # Common::Test::IPCVocabulary::EveryVocabularyConstantThatNamesAChannelMatchesItsWire: every vocabulary constant that names a channel holds that channel's wire

/// Every vocabulary constant that names a channel holds that channel's wire.
#[test]
fn Fn() {
	let Channels: Vec<(&str, &str, String)> = Enum::All()
		.iter()
		.map(|Variant| {
			(Variant.Name(), Variant.AsStr(), Normalize(Variant.Name()))
		})
		.collect();

	let mut Shared = 0usize;

	let mut Matched = 0usize;

	for (Name, Value) in Constants {
		let (Name, Value) = (*Name, *Value);

		let Key = Normalize(
			Aliases
				.iter()
				.find_map(|(Alias, Variant)| {
					(*Alias == Name).then_some(*Variant)
				})
				.unwrap_or(Name),
		);

		if let Some((VariantName, Wire, _)) =
			Channels.iter().find(|(_, _, Norm)| *Norm == Key)
		{
			assert_eq!(
				Value, *Wire,
				"Store::Foundation::Contracts::Vocabulary::IPC::{Name} = {Value:?} disagrees with \
				 Channel::{VariantName} = {Wire:?}"
			);

			Matched += 1;
		}

		if Value.parse::<Enum>().is_ok() {
			Shared += 1;
		}
	}

	assert_eq!(
		Shared, 434,
		"expected 434 Store::Foundation::Contracts::Vocabulary::IPC constants to share a \
		 Channel wire; update this ledger with the registry"
	);

	assert_eq!(
		Matched, Shared,
		"every shared vocabulary wire must name-match a channel variant"
	);
}

use Common::IPC::Channel::Enum;

use super::{
	Aliases::Const as Aliases,
	Constants::Const as Constants,
	Normalize::Fn as Normalize,
};
