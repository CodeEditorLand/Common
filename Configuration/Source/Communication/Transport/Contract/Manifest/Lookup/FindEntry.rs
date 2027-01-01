//! # Transport::Manifest::Lookup::FindEntry: find an entry by id in a slice of entries

/// Find an entry by id in a slice of entries.
pub fn Fn<'A>(Entries:&'A [Entry], ID:&str) -> Option<&'A Entry> {

 	Entries.iter().find(|Each| Each.NoticeID == ID)
}

use super::super::Entry::Entry;
