//! # Common::Test::IPCVocabulary::Normalize: a name with underscores removed and ASCII lowercased

/// A name with underscores removed and ASCII lowercased, so
/// `Commands_Execute` and `CommandsExecute` compare equal.
pub(crate) fn Fn(Name: &str) -> String {

	Name.replace('_', "").to_ascii_lowercase()
}
