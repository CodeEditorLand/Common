//! # Transport::Manifest::Lookup::Record::Query::Entry: find an entry by its id

impl super::super::LookupRecordRow {
	/// Find an entry by its id.
	pub fn Entry(&self, ID: &str) -> Option<&Entry> {
		super::super::super::FindEntry::Fn(&self.Entries, ID)
	}
}

use crate::Transport::Manifest::Entry::Entry;
