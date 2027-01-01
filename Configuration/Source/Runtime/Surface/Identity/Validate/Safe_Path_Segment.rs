//! # Surface::Identity::Validate::Safe_Path_Segment: whether a segment is a safe module-path segment

/// Whether `Segment` is a non-empty module-path segment that is neither `.`
/// nor `..` and contains no whitespace or control characters.
pub(in crate::Runtime::Surface::Identity) fn Fn(Segment:&str) -> bool {

	!Segment.is_empty()

		&& Segment != "."
		&& Segment != ".."
		&& !Segment
			.chars()
			.any(|Each| Each.is_whitespace() || Each.is_control())
}
