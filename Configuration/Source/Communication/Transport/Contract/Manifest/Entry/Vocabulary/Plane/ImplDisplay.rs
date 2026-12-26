//! # Transport::Manifest::Entry::Vocabulary::Plane::ImplDisplay: Display uses the plane's declared spelling

impl fmt::Display for super::Enum {

	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsStr())
	}
}

use std::fmt;
