//! # Common::Vocabulary: typed read model over the derived identifier vocabulary rows
//!
//! ## Contract
//!
//! - `Entry::Entry`: one typed identifier row (`Vocabulary`, `Member`,
//!   `Identifier`, `Ordinal`) projected from a
//!   `Store::Derived::Kind::Enum::IdentifierVocabulary` row.
//! - `View::View::Fn(<Store>) -> Result<View, String>`: read the derived
//!   vocabulary rows from `Target/Knowledge.redb` and build the typed
//!   `BBTreeMap` view.
//! - `View::View::From_Rows(<Rows>) -> Result<View, String>`: build the same
//!   view from typed rows without touching redb.
//! - `Rows` / `Identifiers` return sorted views; `Lookup` / `Member` resolve an
//!   exact identifier string.
//! - The compile-time folded `LanguageID` enum stays in
//!   `Common::Generated::IdentifierVocabulary`; the `Vocabulary` enum names the
//!   nine store-backed vocabularies and is re-exported there with these types.
//!
//! ## Limits
//!
//! - The view is an in-memory snapshot; it does not follow later store commits.
//! - A missing or unreadable store file is refused by `View::View::Fn`; an
//!   absent kind reads as an empty view.

pub mod Entry;

pub mod View;
