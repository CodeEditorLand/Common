//! # Surface::Identity::Validate::Identifier: whether a segment is an ASCII identifier

/// Whether `Segment` is an ASCII identifier (letter or `_`, then alphanumerics
/// or `_`).
pub(in crate::Runtime::Surface::Identity) fn Fn(Segment:&str) -> bool {

	let mut Chars = Segment.chars();

	match Chars.next() {
		Some(First) => {
			(First.is_ascii_alphabetic() || First == '_')

				&& Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		},

		None => false,
	}
}
