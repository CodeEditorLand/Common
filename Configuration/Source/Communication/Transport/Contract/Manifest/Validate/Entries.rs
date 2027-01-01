//! # Transport::Manifest::Validate::Entries: validate a collection of entries

/// Validate a collection of entries: each row, then unique entry ids.
pub fn Fn(Entries: &[Entry]) -> Result<(), String> {
	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Entry in Entries {
		Entry.Validate()?;

		if Entry.NoticeID != Entry.Body.ID {
			return Err(format!(
				"entry {}: NoticeID differs from Body.ID {}",
				Entry.NoticeID, Entry.Body.ID
			));
		}

		if !Seen.insert(Entry.NoticeID.as_str()) {
			return Err(format!("duplicate entry id: {}", Entry.NoticeID));
		}
	}

	Ok(())
}

use bbtree::unsync::BBTreeSet;

use crate::Transport::Manifest::Entry::Entry;
