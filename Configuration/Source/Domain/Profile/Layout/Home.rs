//! # Profile::Layout::Home: home-scoped path fragments
//!
//! ## Contract
//!
//! - `DataDirectory::Const`: `$HOME/.fiddee`'s relative leaf, derived from
//!   `Product::DataFolderName` through the one table
//!   (`Entry::HomeDataDirectory`).
//!
//! ## Limits
//!
//! - Owns the leaf only; the home root is resolved by the consumer.

/// The home-relative product data directory leaf.
pub mod DataDirectory {
	/// The home-relative product data directory leaf.
	pub const Const: &str =
		super::super::Resolve::Relative(super::super::Entry::HomeDataDirectory);
}
