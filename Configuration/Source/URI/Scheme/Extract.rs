//! # Common::URI::Scheme::Extract: extract a URI scheme through the shared URL owner
//!
//! ## Contract
//!
//! - `Fn(Text) -> Option<String>`: trims, extracts the scheme before the first
//!   `:`, validates the RFC 3986 scheme grammar, rejects single-letter Windows
//!   drive prefixes and returns the ASCII-lowercased scheme.
//! - `MUST` delegate to `Hosted::URL::Scheme::Fn`; there is no second scheme
//!   parser.
//!
//! ## Limits
//!
//! - Syntactic extraction only; does not validate the remainder of the URI.

/// Extracts and ASCII-lowercases a syntactically valid URI scheme.
pub fn Fn(Text: &str) -> Option<String> { Hosted::URL::Scheme::Fn(Text) }
