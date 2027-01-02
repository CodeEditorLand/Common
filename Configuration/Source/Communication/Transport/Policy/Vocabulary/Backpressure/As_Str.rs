//! # Transport::Policy::Vocabulary::Backpressure::As_Str: canonical backpressure spelling

impl super::Enum {
	/// Canonical backpressure spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::Bounded => "bounded",

			Self::DropOldest => "dropOldest",

			Self::None => "none",
		}
	}
}
