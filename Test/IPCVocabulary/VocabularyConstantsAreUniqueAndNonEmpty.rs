//! # Common::Test::IPCVocabulary::VocabularyConstantsAreUniqueAndNonEmpty: the vocabulary holds no empty or duplicate wire strings

/// The vocabulary holds no empty or duplicate wire strings.
#[test]
fn Fn() {
	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for (Name, Value) in Constants {
		assert!(
			!Value.is_empty(),
			"Store::Foundation::Contracts::Vocabulary::IPC::{Name} is empty"
		);

		assert!(
			Seen.insert(*Value),
			"duplicate Store::Foundation::Contracts::Vocabulary::IPC value {Value:?} at {Name}"
		);
	}

	assert_eq!(Seen.len(), Constants.len());
}

use bbtree::unsync::BBTreeSet;

use super::Constants::Const as Constants;
