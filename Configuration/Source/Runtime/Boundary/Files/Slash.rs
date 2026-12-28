//! # Common::Boundary::Files::Slash: normalises path separators to `/`

/// Normalises path separators to `/` so report rows are identical on every OS.
pub(in crate::Runtime::Boundary) fn Fn(Text:&str) -> String {

	Hosted::Path::Slash::Fn(Text)
}
