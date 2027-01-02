//! # Common::Provider::Registration: the derived provider-registration family table
//!
//! ## Contract
//!
//! - `Family`: the closed provider-registration family set (language features,
//!   diagnostics, decorations, source control management, tests, debug,
//!   webviews, terminals, tasks, comments, notebooks, chat). Each `Name` is the
//!   matching `Common::ObjectOwnership::Family::Enum` slug, so the ownership
//!   family contract has one vocabulary; this table keeps the provider-specific
//!   key kind, selector, storage and docs helpers.
//! - `Key_Kind`: `Handle`, `Identifier` or `Selector`.
//! - `Rows`: the generated projection derived from versioned upstream VS Code
//!   facts by `Maintain Codegen ObjectOwnership`
//!   (`ProviderRegistrationTable.rs`); one row per family naming its canonical
//!   `Name`, key kind, whether the registration carries a document selector,
//!   the owning Element state (`Owner`), the state map it is stored in
//!   (`Storage`) and its `Docs`.
//! - `Validate`: refuses a missing/duplicate family or name, empty owner,
//!   storage or docs, and a selector flag on a selector-keyed family.
//! - `Render_Rust() -> Result<String, String>` and `Render_TypeScript() ->
//!   String`: pure functions of `Rows`; the Rust projection is formatted
//!   through strict `Hosted::Code::Try_Pretty` and returns a parse failure
//!   instead of the raw token-stream fallback. Common's build script validates
//!   the table, writes both checked-in projections and reruns when this file
//!   changes.
//! - Both projections expose the same family names, key kinds, canonical key
//!   text (`handle:<n>`, `identifier:<text>`, `selector:<text>`), refusal codes
//!   and duplicate/replace/unregister/release semantics.
//! - The TypeScript `ProviderRegistrationBroker` is a thin typed adapter over
//!   the one TypeScript ownership ledger `ObjectOwnershipRegistry` (the mirror
//!   of `Hosted::Object::Registry`), mirroring Rust
//!   `Hosted::Registration::Broker`: the provider key is hex-encoded as the
//!   opaque object ID and the broker write generation is the ledger payload.
//!   The family rows keep only the provider-specific key-kind, selector,
//!   storage and docs helpers; there is no second TypeScript registration map.
//!
//! ## Limits
//!
//! - Pure `std` only: no I/O, no clock, no serialization crate; the build
//!   script owns writing the rendered files.
//! - The broker stores ownership identity, not the provider payload; the owning
//!   state map named by `Storage` keeps the payload keyed by the same key.

/// Schema identifier stamped into both projections.
pub const Schema: &str = "Land.ProviderRegistration/1";

/// Version stamped into both projections.
pub const Version: &str = "1.0.0";

/// Authored owner of the family table.
pub const Owner: &str = "Common::Provider::Registration";

/// Registration key kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Key_Kind {
	Handle,

	Identifier,

	Selector,
}

impl Key_Kind {
	/// Canonical lowercase key-kind word.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Key_Kind::Handle => "handle",

			Key_Kind::Identifier => "identifier",

			Key_Kind::Selector => "selector",
		}
	}
}

/// One authored provider-registration family row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Row {
	/// Family this row declares.
	pub Family: Family,

	/// Canonical family name shared with the TypeScript adapter.
	pub Name: &'static str,

	/// Key kind accepted by the broker for this family.
	pub Key_Kind: Key_Kind,

	/// Whether a registration carries a document selector.
	pub Selector: bool,

	/// Owning Element state that holds the payload and calls the broker.
	pub Owner: &'static str,

	/// State map that stores the provider payload keyed by the registration
	/// key.
	pub Storage: &'static str,

	/// What the family registers and how its key is formed.
	pub Docs: &'static str,
}

include!("../Generated/ProviderRegistrationTable.rs");

/// Returns the row for `Family`.
pub fn Row_Of(Family: Family) -> &'static Row { Family.Row() }

/// Validates the authored family table.
pub fn Validate() -> Result<(), String> {
	let mut Names: Vec<&'static str> = Vec::new();

	for Row in Rows {
		if Row.Name.trim().is_empty() {
			return Err(format!("{:?}: Name must not be empty", Row.Family));
		}

		if Row.Name != Row.Family.As_Str() {
			return Err(format!(
				"{:?}: Name '{}' does not match As_Str '{}'",
				Row.Family,
				Row.Name,
				Row.Family.As_Str()
			));
		}

		if Names.contains(&Row.Name) {
			return Err(format!("duplicate family name '{}'", Row.Name));
		}

		Names.push(Row.Name);

		if Row.Owner.trim().is_empty() {
			return Err(format!("{}: Owner must not be empty", Row.Name));
		}

		if Row.Storage.trim().is_empty() {
			return Err(format!("{}: Storage must not be empty", Row.Name));
		}

		if Row.Docs.trim().is_empty() {
			return Err(format!("{}: Docs must not be empty", Row.Name));
		}

		if Row.Key_Kind == Key_Kind::Selector && !Row.Selector {
			return Err(format!(
				"{}: a selector-keyed family must set Selector",
				Row.Name
			));
		}
	}

	for Family in Family::All {
		if Rows.get(*Family as usize).map(|Row| Row.Family) != Some(*Family) {
			return Err(format!(
				"{:?}: row order does not match Family::All",
				Family
			));
		}
	}

	if Rows.len() != Family::All.len() {
		return Err(format!(
			"table has {} rows for {} families",
			Rows.len(),
			Family::All.len()
		));
	}

	Ok(())
}

/// Symbol used in generated typed adapter method names.
fn Symbol(Family: Family) -> &'static str {
	match Family {
		Family::LanguageFeatures => "LanguageFeature",

		Family::Diagnostics => "Diagnostic",

		Family::Decorations => "Decoration",

		Family::SourceControlManagement => "SourceControl",

		Family::Tests => "Test",

		Family::Debug => "Debug",

		Family::Webviews => "Webview",

		Family::Terminals => "Terminal",

		Family::Tasks => "Task",

		Family::Comments => "Comment",

		Family::Notebooks => "Notebook",

		Family::Chat => "Chat",
	}
}

/// Renders the typed Rust adapter through `quote!` tokens formatted by strict
/// `Hosted::Code::Try_Pretty` (values quoted by `Hosted::Code::Literal`, no
/// hand-built Rust source text); a parse failure is returned as `Err` instead
/// of the unformatted token fallback.
pub fn Render_Rust() -> Result<String, String> {
	let Header: &str = "//! # ProviderRegistration: generated typed provider-registration adapters\n//!\n//! Projected from `Common::Provider::Registration` by Common's build script;\n//! consume through `Common::Generated::ProviderRegistration`. Do not edit by\n//! hand.\n";

	let Schema_Value = Literal(Schema);

	let Version_Value = Literal(Version);

	let Families: Vec<proc_macro2::Ident> = Family::All
		.iter()
		.map(|Family| Hosted::Code::Ident::Fn(&format!("{Family:?}")))
		.collect();

	let mut Family_Order: Vec<u16> = (0..Rows.len() as u16).collect();

	Family_Order.sort_by(|Left, Right| {
		Rows[*Left as usize].Name.cmp(&Rows[*Right as usize].Name)
	});

	let As_Str_Arms: Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Family = Hosted::Code::Ident::Fn(&format!("{:?}", Row.Family));

			let Name = Literal(Row.Name);

			quote::quote! { Family::#Family => #Name }
		})
		.collect();

	let Family_Row: proc_macro2::TokenStream = quote::quote! {
		/// One authored provider-registration family row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
		pub struct Row {
			pub Family: Family,

			pub Name: &'static str,

			pub Key_Kind: Key_Kind,

			pub Selector: bool,

			pub Owner: &'static str,

			pub Storage: &'static str,

			pub Docs: &'static str,
		}
	};

	let mut Pool: Vec<&str> = Vec::new();

	let mut Names: Vec<u16> = Vec::new();

	let mut Owners: Vec<u16> = Vec::new();

	let mut Storages: Vec<u16> = Vec::new();

	let mut Docs: Vec<u16> = Vec::new();

	let mut Selectors: Vec<u16> = Vec::new();

	for Row in Rows {
		Names.push(Intern(&mut Pool, Row.Name));

		Owners.push(Intern(&mut Pool, Row.Owner));

		Storages.push(Intern(&mut Pool, Row.Storage));

		Docs.push(Intern(&mut Pool, Row.Docs));

		Selectors.push(if Row.Selector { 1 } else { 0 });
	}

	let Strings: Vec<proc_macro2::TokenStream> =
		Pool.iter().map(|Value| Literal(Value)).collect();

	let Columns: Vec<proc_macro2::TokenStream> = [
		("NAME", &Names),
		("OWNER", &Owners),
		("STORAGE", &Storages),
		("DOCS", &Docs),
		("SELECTOR", &Selectors),
	]
	.into_iter()
	.map(|(Name, Values)| {
		let Ident = Hosted::Code::Ident::Fn(Name);

		let Doc = format!("Packed column {Name} in row order.");

		let Items: Vec<proc_macro2::TokenStream> = Values
			.iter()
			.map(|Each| {
				let Each = *Each;

				quote::quote! { #Each }
			})
			.collect();

		quote::quote! {
			#[doc = #Doc]
			const #Ident: &[u16] = &[#(#Items),*];
		}
	})
	.collect();

	let Key_Kinds: Vec<proc_macro2::Ident> = Rows
		.iter()
		.map(|Row| Hosted::Code::Ident::Fn(&format!("{:?}", Row.Key_Kind)))
		.collect();

	let Count = Rows.len();

	let First_Family = Hosted::Code::Ident::Fn(&format!(
		"{:?}",
		Rows.first().map(|Row| Row.Family).unwrap_or(Family::LanguageFeatures)
	));

	let Key_Kind_Columns: proc_macro2::TokenStream = quote::quote! {
		/// Packed key kind in row order.
		const KEY_KIND: &[Key_Kind] = &[#(Key_Kind::#Key_Kinds),*];
	};

	let Row_Methods: Vec<proc_macro2::TokenStream> = Rows
		.iter()
		.map(|Row| {
			let Symbol = Symbol(Row.Family);

			let Family = Hosted::Code::Ident::Fn(&format!("{:?}", Row.Family));

			let (Parameter, Value) = match Row.Key_Kind {
				Key_Kind::Handle => (
					quote::quote! { Handle: u64 },
					quote::quote! { Key::Handle(Handle) },
				),

				Key_Kind::Identifier => (
					quote::quote! { ID: &str },
					quote::quote! { Key::Identifier(ID.to_string()) },
				),

				Key_Kind::Selector => (
					quote::quote! { Selector: &str },
					quote::quote! { Key::Selector(Selector.to_string()) },
				),
			};

			let Register = Hosted::Code::Ident::Fn(&format!("Register_{Symbol}"));

			let Replace = Hosted::Code::Ident::Fn(&format!("Replace_{Symbol}"));

			let Release = Hosted::Code::Ident::Fn(&format!("Release_{Symbol}"));

			let Unregister =
				Hosted::Code::Ident::Fn(&format!("Unregister_{Symbol}"));

			let Register_Doc = format!(
				"Registers a `{}` key; a duplicate is refused.",
				Row.Name
			);

			let Replace_Doc = format!(
				"Replaces a `{}` key owned by the same owner.",
				Row.Name
			);

			let Release_Doc =
				format!("Removes a `{}` key without an owner check.", Row.Name);

			let Unregister_Doc =
				format!("Removes a `{}` key when `Owner` holds it.", Row.Name);

			quote::quote! {
				#[doc = #Register_Doc]
				pub fn #Register(&self, #Parameter, Owner: &str) -> Result<Outcome, Refusal> {
					self.Register(Family::#Family, #Value, Owner)
				}

				#[doc = #Replace_Doc]
				pub fn #Replace(&self, #Parameter, Owner: &str) -> Result<Outcome, Refusal> {
					self.Replace(Family::#Family, #Value, Owner)
				}

				#[doc = #Release_Doc]
				pub fn #Release(&self, #Parameter) -> Option<Entry> {
					self.Release(Family::#Family, #Value)
				}

				#[doc = #Unregister_Doc]
				pub fn #Unregister(&self, #Parameter, Owner: &str) -> Result<Entry, Refusal> {
					self.Unregister(Family::#Family, #Value, Owner)
				}
			}
		})
		.collect();

	Hosted::Code::Try_Pretty::Fn(
		quote::quote! {
			/// Schema identifier stamped into the projections.
			pub const Schema: &str = #Schema_Value;

			/// Projection version.
			pub const Version: &str = #Version_Value;

			/// Family of provider registrations.
			#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
			pub enum Family {
				#(#Families),*
			}

			/// Family indices sorted by canonical family name for binary-search lookup.
			const FAMILY_ORDER: &[u16] = &[#(#Family_Order),*];

			impl Family {
				/// Every family in table order.
				pub const All: &'static [Family] = &[#(Family::#Families),*];

				/// Canonical family name.
				pub const fn As_Str(self) -> &'static str {
					match self {
						#(#As_Str_Arms),*
					}
				}

				/// Parses the canonical family name.
				pub fn From_Str(Text: &str) -> Option<Self> {
					let mut Low = 0usize;
					let mut High = FAMILY_ORDER.len();
					while Low < High {
						let Middle = (Low + High) / 2;
						let Index = FAMILY_ORDER[Middle] as usize;
						let Current = Self::All[Index].As_Str();
						if Current == Text {
							return Some(Self::All[Index]);
						}
						if Current < Text {
							Low = Middle + 1;
						} else {
							High = Middle;
						}
					}
					None
				}

				/// The family's authored row.
				pub fn Row(self) -> &'static Row { &Rows[self as usize] }
			}

			#Family_Row

			/// Shared provider-registration string pool.
			const STRINGS: &[&'static str] = &[#(#Strings),*];

			#(#Columns)*

			#Key_Kind_Columns

			const fn Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {
				Pool[Column[Index] as usize]
			}

			const fn Build_Rows() -> [Row; #Count] {
				let mut Built: [Row; #Count] = [Row {
					Family: Family::#First_Family,
					Name: "",
					Key_Kind: Key_Kind::Handle,
					Selector: false,
					Owner: "",
					Storage: "",
					Docs: "",
				}; #Count];

				let mut Index = 0usize;

				while Index < #Count {
					Built[Index] = Row {
						Family: Family::All[Index],
						Name: Text(STRINGS, NAME, Index),
						Key_Kind: KEY_KIND[Index],
						Selector: SELECTOR[Index] != 0,
						Owner: Text(STRINGS, OWNER, Index),
						Storage: Text(STRINGS, STORAGE, Index),
						Docs: Text(STRINGS, DOCS, Index),
					};

					Index += 1;
				}

				Built
			}

			/// The one authored provider-registration family table.
			pub const Rows: &[Row] = &Build_Rows();

			/// Returns the row for `Family`.
			pub fn Row_Of(Family: Family) -> &'static Row { Family.Row() }

			/// Typed provider-registration broker over the authored family table.
			#[derive(Clone, Debug)]
			pub struct Provider_Registration {
				Broker: Arc<Broker>,
			}

			impl Provider_Registration {
				/// Creates an empty broker.
				pub fn New() -> Self { Self { Broker: Arc::new(Broker::New()) } }

				/// Removes every registration and returns how many were removed.
				pub fn Clear(&self) -> usize { self.Broker.Clear() }

				/// Current registration generation.
				pub fn Generation(&self) -> u64 { self.Broker.Generation() }

				/// Number of registrations across every family.
				pub fn Len(&self) -> usize { self.Broker.Len() }

				/// Whether the broker holds no registrations.
				pub fn Is_Empty(&self) -> bool { self.Broker.Is_Empty() }

				/// Registers a new key; an existing key is refused with a typed diagnostic.
				pub fn Register(&self, Family: Family, Key: Key, Owner: &str) -> Result<Outcome, Refusal> {
					let Row = Family.Row();

					if Key.Kind() != Row.Key_Kind {
						return Err(Refusal::Key_Kind(Row.Name, &Key, Row.Key_Kind));
					}

					self.Broker.Register(Row.Name, Key, Owner)
				}

				/// Replaces a registration owned by the same owner, or inserts a new one.
				pub fn Replace(&self, Family: Family, Key: Key, Owner: &str) -> Result<Outcome, Refusal> {
					let Row = Family.Row();

					if Key.Kind() != Row.Key_Kind {
						return Err(Refusal::Key_Kind(Row.Name, &Key, Row.Key_Kind));
					}

					self.Broker.Replace(Row.Name, Key, Owner)
				}

				/// Removes a key without an owner check; used by the owning state on teardown.
				pub fn Release(&self, Family: Family, Key: Key) -> Option<Entry> {
					self.Broker.Release(Family.Row().Name, &Key)
				}

				/// Removes a key when `Owner` holds it.
				pub fn Unregister(&self, Family: Family, Key: Key, Owner: &str) -> Result<Entry, Refusal> {
					let Row = Family.Row();

					if Key.Kind() != Row.Key_Kind {
						return Err(Refusal::Key_Kind(Row.Name, &Key, Row.Key_Kind));
					}

					self.Broker.Unregister(Row.Name, &Key, Owner)
				}

				/// Returns the registration under the key.
				pub fn Get(&self, Family: Family, Key: Key) -> Option<Entry> {
					self.Broker.Get(Family.Row().Name, &Key)
				}

				/// Returns the owner of the key.
				pub fn Owner(&self, Family: Family, Key: Key) -> Option<String> {
					self.Broker.Owner(Family.Row().Name, &Key)
				}

				/// Reports whether the key is registered.
				pub fn Contains(&self, Family: Family, Key: Key) -> bool {
					self.Broker.Contains(Family.Row().Name, &Key)
				}

				/// Returns every registration of the family in ascending key order.
				pub fn Entries(&self, Family: Family) -> Vec<Entry> {
					self.Broker.Entries(Family.Row().Name)
				}

				/// Releases every registration of the family; used by state teardown.
				pub fn Release_Family(&self, Family: Family) -> Vec<Entry> {
					let Name = Family.Row().Name;

					let Entries = self.Broker.Entries(Name);

					for Entry in &Entries {
						let _ = self.Broker.Release(Name, &Entry.Key);
					}

					Entries
				}

				#(#Row_Methods)*
			}

			impl Default for Provider_Registration {
				fn default() -> Self { Self::New() }
			}

			use std::sync::Arc;

			use Hosted::Registration::{
				Broker::Broker,
				Entry::Entry,
				Key::Key,
				Key_Kind::Key_Kind,
				Outcome::Outcome,
				Refusal::Refusal,
			};
		},
	)
	.map(|Body| format!("{Header}\n{Body}"))
	.map_err(|Why| {
		format!(
			"Common::Provider::Registration::Render_Rust: generated Rust projection does not parse as one Rust file: {Why}"
		)
	})
}

/// Quote one Rust string literal through `Hosted::Code::Literal` as tokens.
fn Literal(Value: &str) -> proc_macro2::TokenStream {
	Hosted::Code::Literal::Fn(Value)
		.parse::<proc_macro2::TokenStream>()
		.expect("Hosted::Code::Literal returns one Rust string literal")
}

/// Renders the typed TypeScript adapter.
pub fn Render_TypeScript() -> String {
	let mut Out = String::from(
		r##"/**
* # ProviderRegistration: generated typed provider-registration adapters
*
* Projected from `Common::Provider::Registration` by Common's build script.
* Do not edit by hand.
*
* The broker is a thin typed adapter over the one TypeScript ownership ledger
* (`Element/Common/TypeScript/Function/ObjectOwnershipRegistry.ts`), mirroring
* Rust `Hosted::Registration::Broker` over `Hosted::Object::Registry<u64>`:
* the provider key is hex-encoded as the opaque object ID and the write
* generation is the payload. The family rows keep key-kind, selector, storage
* and docs helpers only. Ledger entries, receipts and rejections are canonical
* Container rows (`Body` access).
*/

"##,
	);

	let _ = write!(
		Out,
		"export const ProviderRegistrationSchema = {:?};\n\n\
export const ProviderRegistrationVersion = {:?};\n\n",
		Schema, Version
	);

	Out.push_str(
		r##"import {
	ObjectOwnershipRegistry,
	type ObjectOwnershipEntry,
	type ObjectOwnershipRejection,
} from "../../Function/ObjectOwnershipRegistry.js";

import type { ObjectOwnershipFamily } from "../ObjectOwnership.js";

"##,
	);

	Out.push_str("export type ProviderRegistrationFamily =\n");

	for (Index, Row) in Rows.iter().enumerate() {
		let _ = write!(
			Out,
			"\t| {:?}{}\n",
			Row.Name,
			if Index + 1 == Rows.len() { ";" } else { "" }
		);
	}

	Out.push_str("\nexport type ProviderRegistrationKeyKind = \"handle\" | \"identifier\" | \"selector\";\n\n");

	Out.push_str(
		"export interface ProviderRegistrationRow {\n\
\treadonly Family: ProviderRegistrationFamily;\n\
\treadonly KeyKind: ProviderRegistrationKeyKind;\n\
\treadonly Selector: boolean;\n\
\treadonly Owner: string;\n\
\treadonly Storage: string;\n\
\treadonly Docs: string;\n\
}\n\n",
	);

	let mut Pool: Vec<&str> = Vec::new();

	let mut Owners: Vec<u16> = Vec::new();

	let mut Storages: Vec<u16> = Vec::new();

	let mut Docs: Vec<u16> = Vec::new();

	for Row in Rows {
		Owners.push(Intern(&mut Pool, Row.Owner));

		Storages.push(Intern(&mut Pool, Row.Storage));

		Docs.push(Intern(&mut Pool, Row.Docs));
	}

	Out.push_str("const ProviderRegistrationStrings = [\n");

	for Value in &Pool {
		let _ = writeln!(Out, "\t{:?},", Value);
	}

	Out.push_str("] as const;\n\n");

	Out.push_str("const ProviderRegistrationColumns: readonly (readonly [ProviderRegistrationFamily, ProviderRegistrationKeyKind, number, number, number, number])[] = [\n");

	for (Index, Row) in Rows.iter().enumerate() {
		let _ = write!(
			Out,
			"\t[{:?}, {:?}, {}, {}, {}, {}],\n",
			Row.Name,
			Row.Key_Kind.As_Str(),
			if Row.Selector { 1 } else { 0 },
			Owners[Index],
			Storages[Index],
			Docs[Index]
		);
	}

	Out.push_str("];\n\nexport const ProviderRegistrationRows: readonly ProviderRegistrationRow[] = ProviderRegistrationColumns.map(([Family, KeyKind, Selector, Owner, Storage, Docs]) => ({\n\tFamily,\n\tKeyKind,\n\tSelector: Selector === 1,\n\tOwner: ProviderRegistrationStrings[Owner]!,\n\tStorage: ProviderRegistrationStrings[Storage]!,\n\tDocs: ProviderRegistrationStrings[Docs]!,\n}));\n\n");

	let mut Order: Vec<usize> = (0..Rows.len()).collect();

	Order.sort_by(|Left, Right| Rows[*Left].Name.cmp(&Rows[*Right].Name));

	Out.push_str("const ProviderRegistrationOrder: readonly number[] = [\n");

	for Index in &Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n");

	Out.push_str(r##"export const ProviderRegistrationRowOf = (
	Family: string,
): ProviderRegistrationRow | undefined => {
	let Low = 0;
	let High = ProviderRegistrationOrder.length - 1;
	while (Low <= High) {
		const Middle = (Low + High) >>> 1;
		const Row = ProviderRegistrationRows[ProviderRegistrationOrder[Middle]!]!;
		if (Row.Family === Family) return Row;
		if (Row.Family < Family) Low = Middle + 1;
		else High = Middle - 1;
	}
	return undefined;
};

export type ProviderRegistrationRefusalCode =
	| "provider.registration.duplicate"
	| "provider.registration.not-owner"
	| "provider.registration.unknown"
	| "provider.registration.invalid"
	| "provider.registration.key-kind";

export interface ProviderRegistrationRefusal {
	readonly Kind: "duplicate" | "not-owner" | "unknown" | "invalid" | "key-kind";
	readonly Code: ProviderRegistrationRefusalCode;
	readonly Family: string;
	readonly Key: string;
	readonly ExistingOwner?: string;
	readonly AttemptedOwner?: string;
	readonly Message: string;
}

export interface ProviderRegistrationEntry {
	readonly Family: string;
	readonly Key: string;
	readonly Owner: string;
	readonly Generation: number;
}

export interface ProviderRegistrationOutcome {
	readonly Entry: ProviderRegistrationEntry;
	readonly Created: boolean;
}

export type ProviderRegistrationResult =
	| { readonly Ok: true; readonly Outcome: ProviderRegistrationOutcome }
	| { readonly Ok: false; readonly Refusal: ProviderRegistrationRefusal };

const ProviderRegistrationAccepted = (
	Outcome: ProviderRegistrationOutcome,
): ProviderRegistrationResult => ({ Ok: true, Outcome });

const ProviderRegistrationRefused = (
	Refusal: ProviderRegistrationRefusal,
): ProviderRegistrationResult => ({ Ok: false, Refusal });

const ProviderRegistrationKeyText = (
	Kind: ProviderRegistrationKeyKind,
	Value: number | string,
): string => `${Kind}:${String(Value)}`;

const ProviderRegistrationTextEncoder = new TextEncoder();

const ProviderRegistrationTextDecoder = new TextDecoder();

const ProviderRegistrationEncodeKey = (Key: string): string => {
	let Encoded = "";
	for (const Byte of ProviderRegistrationTextEncoder.encode(Key)) {
		Encoded += Byte.toString(16).padStart(2, "0");
	}
	return Encoded;
};

const ProviderRegistrationDecodeKey = (ID: string): string | undefined => {
	if (ID.length % 2 !== 0 || !/^[0-9a-fA-F]*$/.test(ID)) return undefined;
	const Bytes = new Uint8Array(ID.length / 2);
	for (let Index = 0; Index < ID.length; Index += 2) {
		Bytes[Index / 2] = Number.parseInt(ID.slice(Index, Index + 2), 16);
	}
	try {
		return ProviderRegistrationTextDecoder.decode(Bytes);
	} catch {
		return undefined;
	}
};

export class ProviderRegistrationBroker {
	private readonly Ledger: ObjectOwnershipRegistry<number>;

	private Generation = 0;

	constructor(
		Ledger: ObjectOwnershipRegistry<number> = new ObjectOwnershipRegistry<number>(),
	) {
		this.Ledger = Ledger;
	}

	private readonly KeyOf = (Key: string): string =>
		ProviderRegistrationEncodeKey(Key);

	private readonly Validate = (
		Family: string,
		Key: string,
		Owner: string,
	): ProviderRegistrationRefusal | undefined => {
		const Row = ProviderRegistrationRowOf(Family);

		if (!Row) {
			return {
				Kind: "invalid",
				Code: "provider.registration.invalid",
				Family,
				Key,
				Message: `provider registration for family '${Family}' is invalid: unknown family`,
			};
		}

		const Colon = Key.indexOf(":");

		const Actual = Colon < 0 ? "" : Key.slice(0, Colon);

		if (Actual !== Row.KeyKind) {
			return {
				Kind: "key-kind",
				Code: "provider.registration.key-kind",
				Family: Row.Family,
				Key,
				Message: `provider registration key '${Key}' for family '${Row.Family}' must be kind '${Row.KeyKind}', not '${Actual}'`,
			};
		}

		if (Owner.trim().length === 0) {
			return {
				Kind: "invalid",
				Code: "provider.registration.invalid",
				Family: Row.Family,
				Key,
				Message: `provider registration for family '${Row.Family}' is invalid: owner must not be empty`,
			};
		}

		if (
			Row.KeyKind !== "handle" &&
			Key.slice(Colon + 1).trim().length === 0
		) {
			return {
				Kind: "invalid",
				Code: "provider.registration.invalid",
				Family: Row.Family,
				Key,
				Message: `provider registration for family '${Row.Family}' is invalid: key text must not be empty`,
			};
		}

		return undefined;
	};

	private readonly RefusalOf = (
		Family: string,
		Key: string,
		Owner: string,
		Rejection: ObjectOwnershipRejection,
	): ProviderRegistrationRefusal => {
		if (Rejection.Body.Kind === "Duplicate") {
			return {
				Kind: "duplicate",
				Code: "provider.registration.duplicate",
				Family,
				Key,
				ExistingOwner: Rejection.Body.ExistingOwner,
				AttemptedOwner: Rejection.Body.AttemptingOwner,
				Message: `provider registration '${Key}' for family '${Family}' is already owned by '${Rejection.Body.ExistingOwner}'; '${Rejection.Body.AttemptingOwner}' was refused`,
			};
		}
		if (Rejection.Body.Kind === "NotOwner") {
			return {
				Kind: "not-owner",
				Code: "provider.registration.not-owner",
				Family,
				Key,
				ExistingOwner: Rejection.Body.ExistingOwner,
				AttemptedOwner: Rejection.Body.AttemptingOwner,
				Message: `provider registration '${Key}' for family '${Family}' is owned by '${Rejection.Body.ExistingOwner}', not '${Rejection.Body.AttemptingOwner}'`,
			};
		}
		if (Rejection.Body.Kind === "Unknown") {
			return {
				Kind: "unknown",
				Code: "provider.registration.unknown",
				Family,
				Key,
				Message: `provider registration '${Key}' for family '${Family}' is not registered`,
			};
		}
		if (Rejection.Body.Kind === "InvalidOwner") {
			return {
				Kind: "invalid",
				Code: "provider.registration.invalid",
				Family,
				Key,
				AttemptedOwner: Owner,
				Message: `provider registration for family '${Family}' is invalid: owner must not be empty`,
			};
		}
		return {
			Kind: "invalid",
			Code: "provider.registration.invalid",
			Family,
			Key,
			Message: `provider registration for family '${Family}' is invalid: invalid key`,
		};
	};

	private readonly EntryOf = (
		Family: string,
		Key: string,
		Entry: ObjectOwnershipEntry<number>,
	): ProviderRegistrationEntry => ({
		Family,
		Key,
		Owner: Entry.Body.Owner,
		Generation: Entry.Body.Value,
	});

	Register(Family: string, Key: string, Owner: string): ProviderRegistrationResult {
		const Refused = this.Validate(Family, Key, Owner);

		if (Refused) return ProviderRegistrationRefused(Refused);

		const Generation = this.Generation + 1;

		const Registered = this.Ledger.Register(
			Family as ObjectOwnershipFamily,
			this.KeyOf(Key),
			Owner,
			Generation,
		);

		if (!Registered.Ok) {
			return ProviderRegistrationRefused(
				this.RefusalOf(Family, Key, Owner, Registered.Rejection),
			);
		}

		this.Generation = Generation;

		return ProviderRegistrationAccepted({
			Entry: { Family, Key, Owner, Generation },
			Created: true,
		});
	}

	Replace(Family: string, Key: string, Owner: string): ProviderRegistrationResult {
		const Refused = this.Validate(Family, Key, Owner);

		if (Refused) return ProviderRegistrationRefused(Refused);

		const Generation = this.Generation + 1;

		const Updated = this.Ledger.Upsert(
			Family as ObjectOwnershipFamily,
			this.KeyOf(Key),
			Owner,
			Generation,
		);

		if (!Updated.Ok) {
			return ProviderRegistrationRefused(
				this.RefusalOf(Family, Key, Owner, Updated.Rejection),
			);
		}

		this.Generation = Generation;

		return ProviderRegistrationAccepted({
			Entry: { Family, Key, Owner, Generation },
			Created: Updated.Value.Body.Created,
		});
	}

	Release(Family: string, Key: string): ProviderRegistrationEntry | undefined {
		const Removed = this.Ledger.Release(
			Family as ObjectOwnershipFamily,
			this.KeyOf(Key),
		);

		if (Removed === undefined) return undefined;

		this.Generation += 1;

		return this.EntryOf(Family, Key, Removed);
	}

	Unregister(
		Family: string,
		Key: string,
		Owner: string,
	): ProviderRegistrationResult {
		const ID = this.KeyOf(Key);

		const Existing = this.Ledger.OwnerOf(
			Family as ObjectOwnershipFamily,
			ID,
		);

		if (Existing === undefined) {
			return ProviderRegistrationRefused({
				Kind: "unknown",
				Code: "provider.registration.unknown",
				Family,
				Key,
				Message: `provider registration '${Key}' for family '${Family}' is not registered`,
			});
		}

		if (Existing !== Owner) {
			return ProviderRegistrationRefused({
				Kind: "not-owner",
				Code: "provider.registration.not-owner",
				Family,
				Key,
				ExistingOwner: Existing,
				AttemptedOwner: Owner,
				Message: `provider registration '${Key}' for family '${Family}' is owned by '${Existing}', not '${Owner}'`,
			});
		}

		const Removed = this.Ledger.Dispose(
			Family as ObjectOwnershipFamily,
			ID,
			Owner,
		);

		if (!Removed.Ok) {
			return ProviderRegistrationRefused(
				this.RefusalOf(Family, Key, Owner, Removed.Rejection),
			);
		}

		this.Generation += 1;

		return ProviderRegistrationAccepted({
			Entry: this.EntryOf(Family, Key, Removed.Value),
			Created: false,
		});
	}

	Get(Family: string, Key: string): ProviderRegistrationEntry | undefined {
		const Entry = this.Ledger.Get(
			Family as ObjectOwnershipFamily,
			this.KeyOf(Key),
		);

		return Entry === undefined ? undefined : this.EntryOf(Family, Key, Entry);
	}

	Owner(Family: string, Key: string): string | undefined {
		return this.Ledger.OwnerOf(
			Family as ObjectOwnershipFamily,
			this.KeyOf(Key),
		);
	}

	Contains(Family: string, Key: string): boolean {
		return this.Ledger.Contains(
			Family as ObjectOwnershipFamily,
			this.KeyOf(Key),
		);
	}

	EntriesOf(Family: string): readonly ProviderRegistrationEntry[] {
		return this.Ledger.Entries()
			.filter((Entry) => Entry.Family === Family)
			.map((Entry) => {
				const Key = ProviderRegistrationDecodeKey(Entry.ID);

				return Key === undefined
					? undefined
					: this.EntryOf(Family, Key, Entry);
			})
			.filter(
				(Entry): Entry is ProviderRegistrationEntry => Entry !== undefined,
			)
			.sort((Left, Right) =>
				Left.Key < Right.Key ? -1 : Left.Key > Right.Key ? 1 : 0,
			);
	}

	ReleaseFamily(Family: string): readonly ProviderRegistrationEntry[] {
		const Entries = this.EntriesOf(Family);

		for (const Entry of Entries) this.Release(Family, Entry.Key);

		return Entries;
	}

	Clear(): number {
		const Count = this.Ledger.Clear();

		this.Generation += 1;

		return Count;
	}

	Len(): number {
		return this.Ledger.Len();
	}

	IsEmpty(): boolean {
		return this.Ledger.IsEmpty();
	}

	CurrentGeneration(): number {
		return this.Generation;
	}"##);

	for Row in Rows {
		let Symbol = Symbol(Row.Family);

		let (Parameter, Value) = match Row.Key_Kind {
			Key_Kind::Handle => {
				(
					"Handle: number",
					format!("ProviderRegistrationKeyText(\"handle\", Handle)"),
				)
			},

			Key_Kind::Identifier => {
				(
					"ID: string",
					"ProviderRegistrationKeyText(\"identifier\", ID)"
						.to_string(),
				)
			},

			Key_Kind::Selector => {
				(
					"Selector: string",
					"ProviderRegistrationKeyText(\"selector\", Selector)"
						.to_string(),
				)
			},
		};

		let _ = write!(
			Out,
			"\n\tRegister{Symbol}({Parameter}, Owner: string): ProviderRegistrationResult {{\n\
\t\treturn this.Register({:?}, {Value}, Owner);\n\
\t}}\n\n\
\tReplace{Symbol}({Parameter}, Owner: string): ProviderRegistrationResult {{\n\
\t\treturn this.Replace({:?}, {Value}, Owner);\n\
\t}}\n\n\
\tRelease{Symbol}({Parameter}): ProviderRegistrationEntry | undefined {{\n\
\t\treturn this.Release({:?}, {Value});\n\
\t}}\n\n\
\tUnregister{Symbol}({Parameter}, Owner: string): ProviderRegistrationResult {{\n\
\t\treturn this.Unregister({:?}, {Value}, Owner);\n\
\t}}\n",
			Row.Name, Row.Name, Row.Name, Row.Name,
		);
	}

	Out.push_str("\n}\n\nexport const GlobalProviderRegistrationBroker = new ProviderRegistrationBroker();\n");

	Out
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn TableValidatesAndCoversEveryFamilyOnce() {
		Validate().expect("valid table");

		assert_eq!(Rows.len(), Family::All.len());

		for Family in Family::All {
			assert_eq!(Row_Of(*Family).Family, *Family);

			assert_eq!(Family::From_Str(Family.As_Str()), Some(*Family));
		}
	}

	#[test]
	fn UnknownFamilyNameIsNotResolved() {
		assert_eq!(Family::From_Str("missing"), None);

		let mut Names: Vec<&'static str> = Vec::new();

		for Row in Rows {
			assert!(!Names.contains(&Row.Name));

			Names.push(Row.Name);
		}
	}

	#[test]
	fn RenderersAreDeterministicAndCarryEveryFamily() {
		let Rust = Render_Rust()
			.expect("the provider-registration table renders one Rust file");

		syn::parse_str::<syn::File>(&Rust)
			.expect("the rendered Rust projection parses as one Rust file");

		let TypeScript = Render_TypeScript();

		assert_eq!(Rust, Render_Rust().expect("deterministic Rust render"));

		assert_eq!(TypeScript, Render_TypeScript());

		for Row in Rows {
			assert!(Rust.contains(Row.Name));

			assert!(TypeScript.contains(Row.Name));
		}

		assert!(!Rust.contains("provider.registration.duplicate"));

		assert!(TypeScript.contains("provider.registration.duplicate"));
	}
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern<'a>(Pool: &mut Vec<&'a str>, Value: &'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}
use std::fmt::Write as _;
