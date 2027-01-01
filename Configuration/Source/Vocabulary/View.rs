//! # Vocabulary::View: typed BBTreeMap view over the derived identifier rows
//!
//! ## Contract
//!
//! - `View::Fn(<Store>) -> Result<View, String>` reads
//!   `Derived::IdentifierVocabulary` from redb and builds the view.
//! - `View::From_Rows(<Rows>) -> Result<View, String>` builds the same view
//!   from typed rows without touching redb.
//! - `Rows(<Vocabulary>)` / `Identifiers(<Vocabulary>)` return sorted views;
//!   `Lookup(<Vocabulary>, <Identifier>)` and `Member(<Vocabulary>,
//!   <Identifier>)` resolve an exact identifier string.
//! - `Len(<Vocabulary>)` returns the row count; `Is_Empty` whether the view
//!   holds no rows at all.
//!
//! ## Limits
//!
//! - The view is an in-memory snapshot; it does not follow later commits.
//! - Building the view holds every row of the kind in memory.
//! - An absent derived kind reads as an empty view; a missing or unreadable
//!   store file is refused.

/// A typed in-memory view: vocabulary -> exact identifier -> entry.
pub struct View {
	Entries: BBTreeMap<Vocabulary, BBTreeMap<String, Entry>>,
}

impl View {
	/// Read the derived vocabulary rows from redb and build the view.
	pub fn Fn(Store: &Path) -> Result<View, String> {
		let Rows = Store::Derived::Read::Fn(
			Store,
			Store::Derived::Kind::DerivedKindEnum::IdentifierVocabulary,
		)?;

		Self::From_Rows(&Rows)
	}

	/// Build the view from typed rows without touching redb.
	pub fn From_Rows(
		Rows: &[Store::Derived::Row::DerivedRowType],
	) -> Result<View, String> {
		let mut Entries: BBTreeMap<Vocabulary, BBTreeMap<String, Entry>> =
			BBTreeMap::new();

		for Each in Entry::From_Rows(Rows)? {
			Entries
				.entry(Each.Vocabulary)
				.or_default()
				.insert(Each.Identifier.clone(), Each);
		}

		Ok(View { Entries })
	}

	/// Every entry of one vocabulary, sorted by exact identifier.
	pub fn Rows(&self, Vocabulary: Vocabulary) -> Vec<&Entry> {
		self.Entries
			.get(&Vocabulary)
			.map(|Each| Each.values().collect())
			.unwrap_or_default()
	}

	/// Every exact identifier of one vocabulary, sorted.
	pub fn Identifiers(&self, Vocabulary: Vocabulary) -> Vec<&str> {
		self.Entries
			.get(&Vocabulary)
			.map(|Each| Each.keys().map(String::as_str).collect())
			.unwrap_or_default()
	}

	/// Resolve one exact identifier string; `None` when unknown.
	pub fn Lookup(
		&self,

		Vocabulary: Vocabulary,

		Identifier: &str,
	) -> Option<&Entry> {
		self.Entries.get(&Vocabulary).and_then(|Each| Each.get(Identifier))
	}

	/// The deterministic member name of one exact identifier string.
	pub fn Member(
		&self,

		Vocabulary: Vocabulary,

		Identifier: &str,
	) -> Option<&str> {
		self.Lookup(Vocabulary, Identifier).map(|Each| Each.Member.as_str())
	}

	/// How many identifiers one vocabulary holds.
	pub fn Len(&self, Vocabulary: Vocabulary) -> usize {
		self.Entries.get(&Vocabulary).map(|Each| Each.len()).unwrap_or(0)
	}

	/// Whether the view holds no rows at all.
	pub fn Is_Empty(&self) -> bool { self.Entries.is_empty() }

	/// The vocabularies that hold at least one row, in stable name order.
	pub fn Vocabularies(&self) -> Vec<Vocabulary> {
		self.Entries.keys().copied().collect()
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Row(
		Key: &str,

		Vocabulary_Name: &str,

		Identifier: &str,

		Member: &str,

		Ordinal: usize,
	) -> Store::Derived::Row::DerivedRowType {
		Store::Derived::Row::DerivedRowType {
			Kind: Store::Derived::Kind::DerivedKindEnum::IdentifierVocabulary,

			Key: Key.to_string(),

			Values: vec![
				Store::Derived::Column::DerivedColumn {
					Name: "Vocabulary".to_string(),

					Value: Store::Derived::Value::DerivedValueEnum::Text(
						Vocabulary_Name.to_string(),
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: "Identifier".to_string(),

					Value: Store::Derived::Value::DerivedValueEnum::Text(
						Identifier.to_string(),
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: "Member".to_string(),

					Value: Store::Derived::Value::DerivedValueEnum::Text(
						Member.to_string(),
					),
				},
				Store::Derived::Column::DerivedColumn {
					Name: "Ordinal".to_string(),

					Value: Store::Derived::Value::DerivedValueEnum::Unsigned(
						Ordinal as u64,
					),
				},
			],

			Provenance: "Maintain.Codegen.Identity@identifier-vocabulary/1"
				.to_string(),

			Source_Digest: String::new(),
		}
	}

	#[test]
	fn View_Resolves_Sorted_Rows() {
		let Rows = vec![
			Row(
				"CommandID/workbench.action.openSettings",
				"CommandID",
				"workbench.action.openSettings",
				"WorkbenchActionOpenSettings",
				1,
			),
			Row(
				"CommandID/editor.action.format",
				"CommandID",
				"editor.action.format",
				"EditorActionFormat",
				0,
			),
		];

		let View = View::From_Rows(&Rows).expect("view");

		assert_eq!(View.Len(Vocabulary::CommandID), 2);

		assert_eq!(View.Len(Vocabulary::ViewID), 0);

		assert_eq!(
			View.Identifiers(Vocabulary::CommandID),
			vec!["editor.action.format", "workbench.action.openSettings"]
		);

		assert_eq!(
			View.Member(Vocabulary::CommandID, "workbench.action.openSettings"),
			Some("WorkbenchActionOpenSettings")
		);

		assert!(View.Lookup(Vocabulary::CommandID, "absent").is_none());

		assert!(!View.Is_Empty());
	}

	#[test]
	fn View_Refuses_Duplicates_Wrong_Kind_And_Unknown_Vocabulary() {
		let Duplicate = vec![
			Row("CommandID/a", "CommandID", "a", "A", 0),
			Row("CommandID/a", "CommandID", "a", "A", 0),
		];

		assert!(View::From_Rows(&Duplicate).is_err());

		let mut Wrong = Row("CommandID/a", "CommandID", "a", "A", 0);

		Wrong.Kind = Store::Derived::Kind::DerivedKindEnum::DecisionPolicy;

		assert!(View::From_Rows(&[Wrong]).is_err());

		let Unknown = Row("Unknown/a", "Unknown", "a", "A", 0);

		assert!(View::From_Rows(&[Unknown]).is_err());
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::{
	Generated::IdentifierVocabulary::Vocabulary,
	Vocabulary::Entry::Entry,
};
