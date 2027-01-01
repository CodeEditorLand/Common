//! # Transport::Manifest::Validate::CheckUnique: refuse duplicate names inside one method or event list

/// Refuse duplicate names inside one method or event list.
pub(in crate::Communication::Transport::Contract::Manifest) fn Fn(
	Label: &str,

	Row: &str,

	Names: &[String],
) -> Result<(), String> {
	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Name in Names {
		super::CheckIdentifier::Fn(Label, Name)?;

		if !Seen.insert(Name.as_str()) {
			return Err(format!("{Row}: duplicate {Label}: {Name}"));
		}
	}

	Ok(())
}

use bbtree::unsync::BBTreeSet;
