//! # Transport::Manifest::Validate::Entries: validate a collection of entries

/// Validate a collection of entries: each row, then unique entry ids.
pub fn Fn(Entries:&[Entry]) -> Result<(), String> {

	let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

	for Entry in Entries {
		Entry.Validate()?;

		if !Seen.insert(Entry.ID.as_str()) {
			return Err(format!("duplicate entry id: {}", Entry.ID));
		}
	}

	Ok(())
}

use bbtree::unsync::BBTreeSet;

use crate::Transport::Manifest::Entry::Entry;
