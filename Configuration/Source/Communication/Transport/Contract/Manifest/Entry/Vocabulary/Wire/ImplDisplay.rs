//! # Transport::Manifest::Entry::Vocabulary::Wire::ImplDisplay: Display uses the wire's declared spelling

impl fmt::Display for super::VocabularyWire {
	fn fmt(&self, Formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsStr())
	}
}

use std::fmt;
