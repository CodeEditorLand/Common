//! # Transport::Manifest::Entry::Vocabulary::Wire::ImplDisplay: Display uses the wire's declared spelling

use std::fmt;

impl fmt::Display for super::Enum {
	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsStr())
	}
}
