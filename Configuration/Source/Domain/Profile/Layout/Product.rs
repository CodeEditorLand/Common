//! # Profile::Layout::Product: product-identity-derived path fragments
//!
//! ## Contract
//!
//! - `DataFolderName::Const`: the dot-directory leaf projected from
//!   `Common::Generated::ProductIdentity::ProductDataFolderName`; every
//!   home-scoped path hangs off it through `Home::DataDirectory`.
//!
//! ## Limits
//!
//! - Projects identity only; the home root itself is resolved by the consumer.

/// The dot-directory leaf projected from the generated product identity.
pub mod DataFolderName {
	/// The product data folder name projected from
	/// `Common::Generated::ProductIdentity`.
	pub const Const: &str =
		crate::Generated::ProductIdentity::ProductDataFolderName;
}
