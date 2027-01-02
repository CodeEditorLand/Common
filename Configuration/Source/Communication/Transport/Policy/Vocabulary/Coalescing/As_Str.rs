//! # Transport::Policy::Vocabulary::Coalescing::As_Str: canonical coalescing spelling

impl super::Enum {
	/// Canonical coalescing spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::MergeByKey => "mergeByKey",

			Self::Bounded => "bounded",

			Self::None => "none",
		}
	}
}
