//! # Vocabulary::Entry: one typed identifier row from the derived vocabulary table
//!
//! ## Contract
//!
//! - `Entry` MUST carry the vocabulary, deterministic member name, exact
//!   identifier string and sorted ordinal.
//! - `Entry::From_Row` MUST refuse a row of another kind, a missing or mistyped
//!   column, an unknown vocabulary name or an empty identifier or member.
//! - `Entry::From_Rows` builds every entry in input order and refuses
//!   duplicates of the same `(Vocabulary, Identifier)`.
//!
//! ## Limits
//!
//! - Owns only the typed projection of one row; the store read and `BBTreeMap`
//!   index live in `Vocabulary::View`.

/// One typed identifier row of the derived vocabulary table.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Entry {
	/// The store-backed vocabulary that owns the identifier.
	pub Vocabulary: Vocabulary,

	/// The deterministic member name (the former generated enum variant).
	pub Member: String,

	/// The exact identifier string.
	pub Identifier: String,

	/// The zero-based position in the vocabulary's sorted exact-string order.
	pub Ordinal: usize,
}

impl Entry {
	/// The stable redb row key `<Vocabulary>/<ExactIdentifier>`.
	pub fn Key(&self) -> String {
		format!("{}/{}", self.Vocabulary.Name(), self.Identifier)
	}

	/// Project one typed derived row into an identifier entry.
	pub fn From_Row(
		Row: &Store::Derived::Row::DerivedRowType,
	) -> Result<Entry, String> {
		if Row.Kind
			!= Store::Derived::Kind::DerivedKindEnum::IdentifierVocabulary
		{
			return Err(format!(
				"identifier vocabulary row `{}` has kind `{}`, not `IdentifierVocabulary`",
				Row.Key,
				Row.Kind.Name()
			));
		}

		let Vocabulary_Name = Text(Row, "Vocabulary")?;

		let Vocabulary =
			Vocabulary::Parse(&Vocabulary_Name).ok_or_else(|| {
				format!(
					"identifier vocabulary row `{}` names unknown vocabulary `{Vocabulary_Name}`",

					Row.Key
				)
			})?;

		let Identifier = Text(Row, "Identifier")?;

		if Identifier.is_empty() {
			return Err(format!(
				"identifier vocabulary row `{}` has an empty Identifier",
				Row.Key
			));
		}

		let Member = Text(Row, "Member")?;

		if Member.is_empty() {
			return Err(format!(
				"identifier vocabulary row `{}` has an empty Member",
				Row.Key
			));
		}

		Ok(Entry {
			Vocabulary,
			Member,
			Identifier,
			Ordinal: Unsigned(Row, "Ordinal")?,
		})
	}

	/// Project every typed derived row into an identifier entry.
	pub fn From_Rows(
		Rows: &[Store::Derived::Row::DerivedRowType],
	) -> Result<Vec<Entry>, String> {
		let mut Out: Vec<Entry> = Vec::with_capacity(Rows.len());

		let mut Seen: BBTreeSet<(Vocabulary, String)> = BBTreeSet::new();

		for Row in Rows {
			let Each = Self::From_Row(Row)?;

			if !Seen.insert((Each.Vocabulary, Each.Identifier.clone())) {
				return Err(format!(
					"identifier vocabulary repeats `{}`",
					Each.Key()
				));
			}

			Out.push(Each);
		}

		Ok(Out)
	}
}

fn Text(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Result<String, String> {
	for Column in &Row.Values {
		if Column.Name == Name {
			return match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::Text(Value) => {
					Ok(Value.clone())
				},

				_ => {
					return Err(format!(
						"identifier vocabulary row `{}` column `{Name}` must be text",
						Row.Key
					));
				},
			};
		}
	}

	Err(format!(
		"identifier vocabulary row `{}` lacks column `{Name}`",
		Row.Key
	))
}

fn Unsigned(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Result<usize, String> {
	for Column in &Row.Values {
		if Column.Name == Name {
			return match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::Unsigned(Value) => {
					usize::try_from(*Value).map_err(|_| {
						format!(
							"identifier vocabulary row `{}` column `{Name}` exceeds usize",
							Row.Key
						)
					})
				},

				_ => {
					return Err(format!(
						"identifier vocabulary row `{}` column `{Name}` must be unsigned",
						Row.Key
					));
				},
			};
		}
	}

	Err(format!(
		"identifier vocabulary row `{}` lacks column `{Name}`",
		Row.Key
	))
}

use bbtree::unsync::BBTreeSet;

use crate::Generated::IdentifierVocabulary::Vocabulary;
