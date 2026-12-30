//! # Common::Provider::Registration: the one authored provider-registration family table
//!
//! ## Contract
//!
//! - `Family`: the closed provider-registration family set (language features,
//!   diagnostics, decorations, source control management, quick diff, tests,
//!   debug, webviews, terminals, tasks, comments, notebooks, chat).
//! - `Key_Kind`: `Handle`, `Identifier` or `Selector`.
//! - `Rows`: one authored row per family naming its canonical `Name`, key kind,
//!   whether the registration carries a document selector, the owning Element
//!   state (`Owner`), the state map it is stored in (`Storage`) and its `Docs`.
//! - `Validate`: refuses a missing/duplicate family or name, empty owner,
//!   storage or docs, and a selector flag on a selector-keyed family.
//! - `Render_Rust` and `Render_TypeScript`: pure functions of `Rows`; Common's
//!   build script validates the table, writes both checked-in projections and
//!   reruns when this file changes.
//! - Both projections expose the same family names, key kinds, canonical key
//!   text (`handle:<n>`, `identifier:<text>`, `selector:<text>`), refusal codes
//!   and duplicate/replace/unregister/release semantics.
//!
//! ## Limits
//!
//! - Pure `std` only: no I/O, no clock, no serialization crate; the build
//!   script owns writing the rendered files.
//! - The broker stores ownership identity, not the provider payload; the owning
//!   state map named by `Storage` keeps the payload keyed by the same key.

/// Schema identifier stamped into both projections.
pub const Schema:&str = "Land.ProviderRegistration/1";

/// Version stamped into both projections.
pub const Version:&str = "1.0.0";

/// Authored owner of the family table.
pub const Owner:&str = "Common::Provider::Registration";

/// One provider-registration family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Family {
	LanguageFeatures,

	Diagnostics,

	Decorations,

	SourceControlManagement,

	QuickDiff,

	Tests,

	Debug,

	Webviews,

	Terminals,

	Tasks,

	Comments,

	Notebooks,

	Chat,
}

impl Family {
	/// Every family in table order.
	pub const All:&'static [Family] = &[
		Family::LanguageFeatures,
		Family::Diagnostics,
		Family::Decorations,
		Family::SourceControlManagement,
		Family::QuickDiff,
		Family::Tests,
		Family::Debug,
		Family::Webviews,
		Family::Terminals,
		Family::Tasks,
		Family::Comments,
		Family::Notebooks,
		Family::Chat,
	];

	/// Canonical lowercase family name.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Family::LanguageFeatures => "languageFeatures",

			Family::Diagnostics => "diagnostics",

			Family::Decorations => "decorations",

			Family::SourceControlManagement => "sourceControlManagement",

			Family::QuickDiff => "quickDiff",

			Family::Tests => "tests",

			Family::Debug => "debug",

			Family::Webviews => "webviews",

			Family::Terminals => "terminals",

			Family::Tasks => "tasks",

			Family::Comments => "comments",

			Family::Notebooks => "notebooks",

			Family::Chat => "chat",
		}
	}

	/// Parses the canonical family name.
	pub fn From_Str(Text:&str) -> Option<Self> {
		Self::All.iter().copied().find(|Each| Each.As_Str() == Text)
	}

	/// The family's authored row.
	pub fn Row(self) -> &'static Row { &Rows[self as usize] }
}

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
	pub Family:Family,

	/// Canonical family name shared with the TypeScript adapter.
	pub Name:&'static str,

	/// Key kind accepted by the broker for this family.
	pub Key_Kind:Key_Kind,

	/// Whether a registration carries a document selector.
	pub Selector:bool,

	/// Owning Element state that holds the payload and calls the broker.
	pub Owner:&'static str,

	/// State map that stores the provider payload keyed by the registration
	/// key.
	pub Storage:&'static str,

	/// What the family registers and how its key is formed.
	pub Docs:&'static str,
}

/// The one authored provider-registration family table.
pub const Rows:&[Row] = &[
	Row {
		Family:Family::LanguageFeatures,

		Name:"languageFeatures",

		Key_Kind:Key_Kind::Identifier,

		Selector:true,

		Owner:"Mountain/ExtensionState::ProviderRegistration",

		Storage:"LanguageProviders",

		Docs:"Language-feature providers keyed by scoped identifier (handle:<n> for Mountain provider handles, registry:<registryKey> for Sky registry entries); selector matching stays in ProviderRegistration::GetProvidersForDocument.",
	},
	Row {
		Family:Family::Diagnostics,

		Name:"diagnostics",

		Key_Kind:Key_Kind::Identifier,

		Selector:false,

		Owner:"Mountain/FeatureState::Diagnostics",

		Storage:"DiagnosticsMap",

		Docs:"Diagnostic collections keyed by owner id; repeated sets by the same owner replace that owner's collection.",
	},
	Row {
		Family:Family::Decorations,

		Name:"decorations",

		Key_Kind:Key_Kind::Identifier,

		Selector:false,

		Owner:"Mountain/FeatureState::Decorations",

		Storage:"KnownTypeKeys",

		Docs:"Decoration type keys lazily registered by the decorations state; the first registration wins and a duplicate is refused.",
	},
	Row {
		Family:Family::SourceControlManagement,

		Name:"sourceControlManagement",

		Key_Kind:Key_Kind::Identifier,

		Selector:false,

		Owner:"Mountain/Sky SCM single owner",

		Storage:"none (SCM registration closed)",

		Docs:"SCM provider ids; the SCM single-owner closure removed Mountain SCM state, so the row keeps the typed id key for providers that register through the broker.",
	},
	Row {
		Family:Family::QuickDiff,

		Name:"quickDiff",

		Key_Kind:Key_Kind::Identifier,

		Selector:true,

		Owner:"Mountain/MainThread.Services",

		Storage:"QuickDiffProviders",

		Docs:"Quick-diff providers keyed by provider id; the document selector is part of the stored registration.",
	},
	Row {
		Family:Family::Tests,

		Name:"tests",

		Key_Kind:Key_Kind::Identifier,

		Selector:false,

		Owner:"Mountain/TestProviderState + MainThread.Testing",

		Storage:"Controllers",

		Docs:"Test controllers keyed by controller identifier; the controller mirror is MainThread.Testing.Controllers.",
	},
	Row {
		Family:Family::Debug,

		Name:"debug",

		Key_Kind:Key_Kind::Identifier,

		Selector:false,

		Owner:"Mountain/FeatureState::Debug",

		Storage:"DebugConfigurationProviders / DebugAdapterDescriptorFactories",

		Docs:"Debug configuration providers and adapter descriptor factories keyed by scoped provider handle (configuration:<handle>, factory:<handle>); per-debug-type order stays in DebugConfigurationProviderLists.",
	},
	Row {
		Family:Family::Webviews,

		Name:"webviews",

		Key_Kind:Key_Kind::Identifier,

		Selector:false,

		Owner:"Mountain/FeatureState::Webviews",

		Storage:"ViewProviders / Serializers",

		Docs:"Webview view providers and panel serializers keyed by view:<id> or serializer:<viewType>; the stored registration carries the sidecar and handle.",
	},
	Row {
		Family:Family::Terminals,

		Name:"terminals",

		Key_Kind:Key_Kind::Identifier,

		Selector:false,

		Owner:"Mountain/MainThread.Services",

		Storage:"TerminalQuickFixProviders / TerminalCompletionProviders",

		Docs:"Terminal quick-fix and completion providers keyed by scoped provider handle; terminal profiles belong to the terminal-profile owner.",
	},
	Row {
		Family:Family::Tasks,

		Name:"tasks",

		Key_Kind:Key_Kind::Handle,

		Selector:false,

		Owner:"Mountain/FeatureState::Tasks",

		Storage:"TaskProviders",

		Docs:"Ext-host task providers keyed by their numeric provider handle; the task type is the owner identity.",
	},
	Row {
		Family:Family::Comments,

		Name:"comments",

		Key_Kind:Key_Kind::Identifier,

		Selector:false,

		Owner:"Mountain/MainThread.Services",

		Storage:"CommentControllers",

		Docs:"Comment controllers keyed by their minted handle text; comment threads stay under CommentThreads.",
	},
	Row {
		Family:Family::Notebooks,

		Name:"notebooks",

		Key_Kind:Key_Kind::Identifier,

		Selector:false,

		Owner:"Mountain/FeatureState::MainThread.Notebooks",

		Storage:"Serializers / Controllers / Renderers / CellStatusBarProviders / KernelSourceActionProviders",

		Docs:"Notebook serializer, controller, renderer, status-bar and kernel source-action providers keyed by scoped handle or id.",
	},
	Row {
		Family:Family::Chat,

		Name:"chat",

		Key_Kind:Key_Kind::Identifier,

		Selector:false,

		Owner:"Mountain/FeatureState::MainThread.Chat + Services",

		Storage:"Agents / AgentCompletionsProviders / ParticipantDetectionProviders / SessionCustomizationProviders / PromptFileProviders / SessionContentProviders / ContextProviders / DebugLogProviders / ChatCustomProvider registries",

		Docs:"Chat agent, completion, participant, customization, prompt-file, session-content, context, debug-log and custom-agent providers keyed by scoped id or handle text.",
	},
];

/// Returns the row for `Family`.
pub fn Row_Of(Family:Family) -> &'static Row { Family.Row() }

/// Validates the authored family table.
pub fn Validate() -> Result<(), String> {
	let mut Names:Vec<&'static str> = Vec::new();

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
fn Symbol(Family:Family) -> &'static str {
	match Family {
		Family::LanguageFeatures => "LanguageFeature",

		Family::Diagnostics => "Diagnostic",

		Family::Decorations => "Decoration",

		Family::SourceControlManagement => "SourceControl",

		Family::QuickDiff => "QuickDiff",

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

/// Renders the typed Rust adapter.
pub fn Render_Rust() -> String {
	let mut Out = String::from(
		"//! # ProviderRegistration: generated typed provider-registration adapters\n\
//!\n\
//! Projected from `Common::Provider::Registration` by Common's build script;\n\
//! consume through `Common::Generated::ProviderRegistration`. Do not edit by\n\
//! hand.\n\n",
	);

	let _ = write!(
		Out,
		"/// Schema identifier stamped into the projections.\npub const Schema:&str = {:?};\n\n\
/// Projection version.\npub const Version:&str = {:?};\n\n",
		Schema, Version
	);

	Out.push_str(
		"/// Family of provider registrations.\n\
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\n\
pub enum Family {\n",
	);

	for Family in Family::All {
		let _ = write!(Out, "\t{:?},\n\n", Family);
	}

	Out.push_str("}\n\n/// Family indices sorted by canonical family name for binary-search lookup.\nconst FAMILY_ORDER:&[u16] = &[\n");

	let mut Family_Order:Vec<u16> = (0..Rows.len() as u16).collect();

	Family_Order.sort_by(|Left, Right| {
		Rows[*Left as usize].Name.cmp(&Rows[*Right as usize].Name)
	});

	for Index in &Family_Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\nimpl Family {\n");

	Out.push_str("\t/// Every family in table order.\n\tpub const All:&'static [Family] = &[\n");

	for Family in Family::All {
		let _ = write!(Out, "\t\tFamily::{:?},\n", Family);
	}

	Out.push_str("\t];\n\n\t/// Canonical family name.\n\tpub const fn As_Str(self) -> &'static str {\n\t\tmatch self {\n");

	for Row in Rows {
		let _ = write!(
			Out,
			"\t\t\tFamily::{:?} => {:?},\n\n",
			Row.Family, Row.Name
		);
	}

	Out.push_str("\t\t}\n\t}\n\n\t/// Parses the canonical family name.\n\tpub fn From_Str(Text:&str) -> Option<Self> {\n\t\tlet mut Low = 0usize;\n\t\tlet mut High = FAMILY_ORDER.len();\n\t\twhile Low < High {\n\t\t\tlet Middle = (Low + High) / 2;\n\t\t\tlet Index = FAMILY_ORDER[Middle] as usize;\n\t\t\tlet Current = Self::All[Index].As_Str();\n\t\t\tif Current == Text {\n\t\t\t\treturn Some(Self::All[Index]);\n\t\t\t}\n\t\t\tif Current < Text {\n\t\t\t\tLow = Middle + 1;\n\t\t\t} else {\n\t\t\t\tHigh = Middle;\n\t\t\t}\n\t\t}\n\t\tNone\n\t}\n\n");

	Out.push_str("\t/// The family's authored row.\n\tpub fn Row(self) -> &'static Row { &Rows[self as usize] }\n}\n\n");

	Out.push_str(
		"/// One authored provider-registration family row.\n\
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\n\
pub struct Row {\n\
\tpub Family:Family,\n\n\
\tpub Name:&'static str,\n\n\
\tpub Key_Kind:Key_Kind,\n\n\
\tpub Selector:bool,\n\n\
\tpub Owner:&'static str,\n\n\
\tpub Storage:&'static str,\n\n\
\tpub Docs:&'static str,\n\
}\n\n",
	);

	let mut Pool:Vec<&str> = Vec::new();

	let mut Names:Vec<u16> = Vec::new();

	let mut Owners:Vec<u16> = Vec::new();

	let mut Storages:Vec<u16> = Vec::new();

	let mut Docs:Vec<u16> = Vec::new();

	let mut Selectors:Vec<u16> = Vec::new();

	for Row in Rows {
		Names.push(Intern(&mut Pool, Row.Name));

		Owners.push(Intern(&mut Pool, Row.Owner));

		Storages.push(Intern(&mut Pool, Row.Storage));

		Docs.push(Intern(&mut Pool, Row.Docs));

		Selectors.push(if Row.Selector { 1 } else { 0 });
	}

	Out.push_str("/// Shared provider-registration string pool.\nconst STRINGS:&[&'static str] = &[\n");

	for Value in &Pool {
		let _ = write!(Out, "\t{:?},\n", Value);
	}

	Out.push_str("];\n\n");

	for (Name, Values) in [
		("NAME", &Names),
		("OWNER", &Owners),
		("STORAGE", &Storages),
		("DOCS", &Docs),
		("SELECTOR", &Selectors),
	] {
		let _ = write!(Out, "/// Packed column {Name} in row order.\nconst {Name}:&[u16] = &[\n");

		for Chunk in Values.chunks(16) {
			let Line:Vec<String> = Chunk.iter().map(|Each| Each.to_string()).collect();

			let _ = write!(Out, "\t{},\n", Line.join(", "));
		}

		Out.push_str("];\n\n");
	}

	Out.push_str("/// Packed key kind in row order.\nconst KEY_KIND:&[Key_Kind] = &[\n");

	for Row in Rows {
		let _ = write!(Out, "\tKey_Kind::{:?},\n", Row.Key_Kind);
	}

	Out.push_str("];\n\n");

	Out.push_str("const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let Count = Rows.len();

	let First_Family = Rows.first().map(|Row| Row.Family).unwrap_or(Family::LanguageFeatures);

	let _ = write!(
		Out,
		"const fn Build_Rows() -> [Row; {Count}] {{\n\tlet mut Rows:[Row; {Count}] = [Row {{\n\t\tFamily:Family::{First_Family:?},\n\t\tName:\"\",\n\t\tKey_Kind:Key_Kind::Handle,\n\t\tSelector:false,\n\t\tOwner:\"\",\n\t\tStorage:\"\",\n\t\tDocs:\"\",\n\t}}; {Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Count} {{\n\t\tRows[Index] = Row {{\n\t\t\tFamily:Family::All[Index],\n\t\t\tName:Text(STRINGS, NAME, Index),\n\t\t\tKey_Kind:KEY_KIND[Index],\n\t\t\tSelector:SELECTOR[Index] != 0,\n\t\t\tOwner:Text(STRINGS, OWNER, Index),\n\t\t\tStorage:Text(STRINGS, STORAGE, Index),\n\t\t\tDocs:Text(STRINGS, DOCS, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n/// The one authored provider-registration family table.\npub const Rows:&[Row] = &Build_Rows();\n\n"
	);

	Out.push_str("/// Returns the row for `Family`.\npub fn Row_Of(Family:Family) -> &'static Row { Family.Row() }\n\n");

	Out.push_str(
		"/// Typed provider-registration broker over the authored family table.\n\
#[derive(Clone, Debug)]\n\
pub struct Provider_Registration {\n\
\tBroker:Arc<Broker>,\n\
}\n\n\
impl Provider_Registration {\n\
\t/// Creates an empty broker.\n\
\tpub fn New() -> Self { Self { Broker:Arc::new(Broker::New()) } }\n\n\
\t/// Removes every registration and returns how many were removed.\n\
\tpub fn Clear(&self) -> usize { self.Broker.Clear() }\n\n\
\t/// Current registration generation.\n\
\tpub fn Generation(&self) -> u64 { self.Broker.Generation() }\n\n\
\t/// Number of registrations across every family.\n\
\tpub fn Len(&self) -> usize { self.Broker.Len() }\n\n\
\t/// Whether the broker holds no registrations.\n\
\tpub fn Is_Empty(&self) -> bool { self.Broker.Is_Empty() }\n\n\
\t/// Registers a new key; an existing key is refused with a typed diagnostic.\n\
\tpub fn Register(&self, Family:Family, Key:Key, Owner:&str) -> Result<Outcome, Refusal> {\n\
\t\tlet Row = Family.Row();\n\n\
\t\tif Key.Kind() != Row.Key_Kind {\n\
\t\t\treturn Err(Refusal::Key_Kind(Row.Name, &Key, Row.Key_Kind));\n\
\t\t}\n\n\
\t\tself.Broker.Register(Row.Name, Key, Owner)\n\
\t}\n\n\
\t/// Replaces a registration owned by the same owner, or inserts a new one.\n\
\tpub fn Replace(&self, Family:Family, Key:Key, Owner:&str) -> Result<Outcome, Refusal> {\n\
\t\tlet Row = Family.Row();\n\n\
\t\tif Key.Kind() != Row.Key_Kind {\n\
\t\t\treturn Err(Refusal::Key_Kind(Row.Name, &Key, Row.Key_Kind));\n\
\t\t}\n\n\
\t\tself.Broker.Replace(Row.Name, Key, Owner)\n\
\t}\n\n\
\t/// Removes a key without an owner check; used by the owning state on teardown.\n\
\tpub fn Release(&self, Family:Family, Key:Key) -> Option<Entry> {\n\
\t\tself.Broker.Release(Family.Row().Name, &Key)\n\
\t}\n\n\
\t/// Removes a key when `Owner` holds it.\n\
\tpub fn Unregister(&self, Family:Family, Key:Key, Owner:&str) -> Result<Entry, Refusal> {\n\
\t\tlet Row = Family.Row();\n\n\
\t\tif Key.Kind() != Row.Key_Kind {\n\
\t\t\treturn Err(Refusal::Key_Kind(Row.Name, &Key, Row.Key_Kind));\n\
\t\t}\n\n\
\t\tself.Broker.Unregister(Row.Name, &Key, Owner)\n\
\t}\n\n\
\t/// Returns the registration under the key.\n\
\tpub fn Get(&self, Family:Family, Key:Key) -> Option<Entry> {\n\
\t\tself.Broker.Get(Family.Row().Name, &Key)\n\
\t}\n\n\
\t/// Returns the owner of the key.\n\
\tpub fn Owner(&self, Family:Family, Key:Key) -> Option<String> {\n\
\t\tself.Broker.Owner(Family.Row().Name, &Key)\n\
\t}\n\n\
\t/// Reports whether the key is registered.\n\
\tpub fn Contains(&self, Family:Family, Key:Key) -> bool {\n\
\t\tself.Broker.Contains(Family.Row().Name, &Key)\n\
\t}\n\n\
\t/// Returns every registration of the family in ascending key order.\n\
\tpub fn Entries(&self, Family:Family) -> Vec<Entry> {\n\
\t\tself.Broker.Entries(Family.Row().Name)\n\
\t}\n\n\
\t/// Releases every registration of the family; used by state teardown.\n\
\tpub fn Release_Family(&self, Family:Family) -> Vec<Entry> {\n\
\t\tlet Name = Family.Row().Name;\n\n\
\t\tlet Entries = self.Broker.Entries(Name);\n\n\
\t\tfor Entry in &Entries {\n\
\t\t\tlet _ = self.Broker.Release(Name, &Entry.Key);\n\
\t\t}\n\n\
\t\tEntries\n\
\t}\n",
	);

	for Row in Rows {
		let Symbol = Symbol(Row.Family);

		let (Parameter, Value) = match Row.Key_Kind {
			Key_Kind::Handle => {
				("Handle:u64", "Key::Handle(Handle)".to_string())
			},

			Key_Kind::Identifier => {
				("ID:&str", "Key::Identifier(ID.to_string())".to_string())
			},

			Key_Kind::Selector => {
				(
					"Selector:&str",
					"Key::Selector(Selector.to_string())".to_string(),
				)
			},
		};

		let _ = write!(
			Out,
			"\n\t/// Registers a `{}` key; a duplicate is refused.\n\
\tpub fn Register_{Symbol}(&self, {Parameter}, Owner:&str) -> Result<Outcome, Refusal> {{\n\
\t\tself.Register(Family::{:?}, {Value}, Owner)\n\
\t}}\n\n\
\t/// Replaces a `{}` key owned by the same owner.\n\
\tpub fn Replace_{Symbol}(&self, {Parameter}, Owner:&str) -> Result<Outcome, Refusal> {{\n\
\t\tself.Replace(Family::{:?}, {Value}, Owner)\n\
\t}}\n\n\
\t/// Removes a `{}` key without an owner check.\n\
\tpub fn Release_{Symbol}(&self, {Parameter}) -> Option<Entry> {{\n\
\t\tself.Release(Family::{:?}, {Value})\n\
\t}}\n\n\
\t/// Removes a `{}` key when `Owner` holds it.\n\
\tpub fn Unregister_{Symbol}(&self, {Parameter}, Owner:&str) -> Result<Entry, Refusal> {{\n\
\t\tself.Unregister(Family::{:?}, {Value}, Owner)\n\
\t}}\n",
			Row.Name,
			Row.Family,
			Row.Name,
			Row.Family,
			Row.Name,
			Row.Family,
			Row.Name,
			Row.Family,
		);
	}

	Out.push_str("\n}\n\nimpl Default for Provider_Registration {\n\tfn default() -> Self { Self::New() }\n}\n\n");

	Out.push_str(
		"use std::sync::Arc;\n\n\
use Hosted::Registration::{\n\
\tBroker::Broker,\n\
\tEntry::Entry,\n\
\tKey::Key,\n\
\tKey_Kind::Key_Kind,\n\
\tOutcome::Outcome,\n\
\tRefusal::Refusal,\n\
};\n",
	);

	Out
}

/// Renders the typed TypeScript adapter.
pub fn Render_TypeScript() -> String {
	let mut Out = String::from(
		"/**\n\
 * # ProviderRegistration: generated typed provider-registration adapters\n\
 *\n\
 * Projected from `Common::Provider::Registration` by Common's build script.\n\
 * Do not edit by hand.\n\
 */\n\n",
	);

	let _ = write!(
		Out,
		"export const ProviderRegistrationSchema = {:?};\n\n\
export const ProviderRegistrationVersion = {:?};\n\n",
		Schema, Version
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

	let mut Pool:Vec<&str> = Vec::new();

	let mut Owners:Vec<u16> = Vec::new();

	let mut Storages:Vec<u16> = Vec::new();

	let mut Docs:Vec<u16> = Vec::new();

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

	let mut Order:Vec<usize> = (0..Rows.len()).collect();

	Order.sort_by(|Left, Right| Rows[*Left].Name.cmp(&Rows[*Right].Name));

	Out.push_str("const ProviderRegistrationOrder: readonly number[] = [\n");

	for Index in &Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"export const ProviderRegistrationRowOf = (\n\
\tFamily: string,\n\
): ProviderRegistrationRow | undefined => {\n\
\tlet Low = 0;\n\
\tlet High = ProviderRegistrationOrder.length - 1;\n\
\twhile (Low <= High) {\n\
\t\tconst Middle = (Low + High) >>> 1;\n\
\t\tconst Row = ProviderRegistrationRows[ProviderRegistrationOrder[Middle]!]!;\n\
\t\tif (Row.Family === Family) return Row;\n\
\t\tif (Row.Family < Family) Low = Middle + 1;\n\
\t\telse High = Middle - 1;\n\
\t}\n\
\treturn undefined;\n\
};\n\n\
export type ProviderRegistrationRefusalCode =\n\
\t| \"provider.registration.duplicate\"\n\
\t| \"provider.registration.not-owner\"\n\
\t| \"provider.registration.unknown\"\n\
\t| \"provider.registration.invalid\"\n\
\t| \"provider.registration.key-kind\";\n\n\
export interface ProviderRegistrationRefusal {\n\
\treadonly Kind: \"duplicate\" | \"not-owner\" | \"unknown\" | \"invalid\" | \"key-kind\";\n\
\treadonly Code: ProviderRegistrationRefusalCode;\n\
\treadonly Family: string;\n\
\treadonly Key: string;\n\
\treadonly ExistingOwner?: string;\n\
\treadonly AttemptedOwner?: string;\n\
\treadonly Message: string;\n\
}\n\n\
export interface ProviderRegistrationEntry {\n\
\treadonly Family: string;\n\
\treadonly Key: string;\n\
\treadonly Owner: string;\n\
\treadonly Generation: number;\n\
}\n\n\
export interface ProviderRegistrationOutcome {\n\
\treadonly Entry: ProviderRegistrationEntry;\n\
\treadonly Created: boolean;\n\
}\n\n\
export type ProviderRegistrationResult =\n\
\t| { readonly Ok: true; readonly Outcome: ProviderRegistrationOutcome }\n\
\t| { readonly Ok: false; readonly Refusal: ProviderRegistrationRefusal };\n\n\
const ProviderRegistrationAccepted = (\n\
\tOutcome: ProviderRegistrationOutcome,\n\
): ProviderRegistrationResult => ({ Ok: true, Outcome });\n\n\
const ProviderRegistrationRefused = (\n\
\tRefusal: ProviderRegistrationRefusal,\n\
): ProviderRegistrationResult => ({ Ok: false, Refusal });\n\n\
const ProviderRegistrationKeyText = (\n\
\tKind: ProviderRegistrationKeyKind,\n\
\tValue: number | string,\n\
): string => `${Kind}:${String(Value)}`;\n\n\
export class ProviderRegistrationBroker {\n\
\tprivate readonly Entries = new Map<string, ProviderRegistrationEntry>();\n\
\n\
\tprivate Generation = 0;\n\
\n\
\tprivate readonly KeyOf = (Family: string, Key: string): string =>\n\
\t\t`${Family}\\u0000${Key}`;\n\
\n\
\tprivate readonly Validate = (\n\
\t\tFamily: string,\n\
\t\tKey: string,\n\
\t\tOwner: string,\n\
\t): ProviderRegistrationRefusal | undefined => {\n\
\t\tconst Row = ProviderRegistrationRowOf(Family);\n\
\n\
\t\tif (!Row) {\n\
\t\t\treturn {\n\
\t\t\t\tKind: \"invalid\",\n\
\t\t\t\tCode: \"provider.registration.invalid\",\n\
\t\t\t\tFamily,\n\
\t\t\t\tKey,\n\
\t\t\t\tMessage: `provider registration for family '${Family}' is invalid: unknown family`,\n\
\t\t\t};\n\
\t\t}\n\
\n\
\t\tconst Colon = Key.indexOf(\":\");\n\
\n\
\t\tconst Actual = Colon < 0 ? \"\" : Key.slice(0, Colon);\n\
\n\
\t\tif (Actual !== Row.KeyKind) {\n\
\t\t\treturn {\n\
\t\t\t\tKind: \"key-kind\",\n\
\t\t\t\tCode: \"provider.registration.key-kind\",\n\
\t\t\t\tFamily: Row.Family,\n\
\t\t\t\tKey,\n\
\t\t\t\tMessage: `provider registration key '${Key}' for family '${Row.Family}' must be kind '${Row.KeyKind}', not '${Actual}'`,\n\
\t\t\t};\n\
\t\t}\n\
\n\
\t\tif (Owner.trim().length === 0) {\n\
\t\t\treturn {\n\
\t\t\t\tKind: \"invalid\",\n\
\t\t\t\tCode: \"provider.registration.invalid\",\n\
\t\t\t\tFamily: Row.Family,\n\
\t\t\t\tKey,\n\
\t\t\t\tMessage: `provider registration for family '${Row.Family}' is invalid: owner must not be empty`,\n\
\t\t\t};\n\
\t\t}\n\
\n\
\t\tif (\n\
\t\t\tRow.KeyKind !== \"handle\" &&\n\
\t\t\tKey.slice(Colon + 1).trim().length === 0\n\
\t\t) {\n\
\t\t\treturn {\n\
\t\t\t\tKind: \"invalid\",\n\
\t\t\t\tCode: \"provider.registration.invalid\",\n\
\t\t\t\tFamily: Row.Family,\n\
\t\t\t\tKey,\n\
\t\t\t\tMessage: `provider registration for family '${Row.Family}' is invalid: key text must not be empty`,\n\
\t\t\t};\n\
\t\t}\n\
\n\
\t\treturn undefined;\n\
\t};\n\
\n\
\tRegister(Family: string, Key: string, Owner: string): ProviderRegistrationResult {\n\
\t\tconst Refused = this.Validate(Family, Key, Owner);\n\
\n\
\t\tif (Refused) return ProviderRegistrationRefused(Refused);\n\
\n\
\t\tconst Slot = this.KeyOf(Family, Key);\n\
\n\
\t\tconst Existing = this.Entries.get(Slot);\n\
\n\
\t\tif (Existing) {\n\
\t\t\treturn ProviderRegistrationRefused({\n\
\t\t\t\tKind: \"duplicate\",\n\
\t\t\t\tCode: \"provider.registration.duplicate\",\n\
\t\t\t\tFamily,\n\
\t\t\t\tKey,\n\
\t\t\t\tExistingOwner: Existing.Owner,\n\
\t\t\t\tAttemptedOwner: Owner,\n\
\t\t\t\tMessage: `provider registration '${Key}' for family '${Family}' is already owned by '${Existing.Owner}'; '${Owner}' was refused`,\n\
\t\t\t});\n\
\t\t}\n\
\n\
\t\tthis.Generation += 1;\n\
\n\
\t\tconst Entry: ProviderRegistrationEntry = {\n\
\t\t\tFamily,\n\
\t\t\tKey,\n\
\t\t\tOwner,\n\
\t\t\tGeneration: this.Generation,\n\
\t\t};\n\
\n\
\t\tthis.Entries.set(Slot, Entry);\n\
\n\
\t\treturn ProviderRegistrationAccepted({ Entry, Created: true });\n\
\t}\n\
\n\
\tReplace(Family: string, Key: string, Owner: string): ProviderRegistrationResult {\n\
\t\tconst Refused = this.Validate(Family, Key, Owner);\n\
\n\
\t\tif (Refused) return ProviderRegistrationRefused(Refused);\n\
\n\
\t\tconst Slot = this.KeyOf(Family, Key);\n\
\n\
\t\tconst Existing = this.Entries.get(Slot);\n\
\n\
\t\tif (Existing && Existing.Owner !== Owner) {\n\
\t\t\treturn ProviderRegistrationRefused({\n\
\t\t\t\tKind: \"duplicate\",\n\
\t\t\t\tCode: \"provider.registration.duplicate\",\n\
\t\t\t\tFamily,\n\
\t\t\t\tKey,\n\
\t\t\t\tExistingOwner: Existing.Owner,\n\
\t\t\t\tAttemptedOwner: Owner,\n\
\t\t\t\tMessage: `provider registration '${Key}' for family '${Family}' is already owned by '${Existing.Owner}'; '${Owner}' was refused`,\n\
\t\t\t});\n\
\t\t}\n\
\n\
\t\tthis.Generation += 1;\n\
\n\
\t\tconst Entry: ProviderRegistrationEntry = {\n\
\t\t\tFamily,\n\
\t\t\tKey,\n\
\t\t\tOwner,\n\
\t\t\tGeneration: this.Generation,\n\
\t\t};\n\
\n\
\t\tthis.Entries.set(Slot, Entry);\n\
\n\
\t\treturn ProviderRegistrationAccepted({\n\
\t\t\tEntry,\n\
\t\t\tCreated: Existing === undefined,\n\
\t\t});\n\
\t}\n\
\n\
\tRelease(Family: string, Key: string): ProviderRegistrationEntry | undefined {\n\
\t\tconst Slot = this.KeyOf(Family, Key);\n\
\n\
\t\tconst Removed = this.Entries.get(Slot);\n\
\n\
\t\tif (Removed) {\n\
\t\t\tthis.Entries.delete(Slot);\n\
\n\
\t\t\tthis.Generation += 1;\n\
\t\t}\n\
\n\
\t\treturn Removed;\n\
\t}\n\
\n\
\tUnregister(\n\
\t\tFamily: string,\n\
\t\tKey: string,\n\
\t\tOwner: string,\n\
\t): ProviderRegistrationResult {\n\
\t\tconst Slot = this.KeyOf(Family, Key);\n\
\n\
\t\tconst Existing = this.Entries.get(Slot);\n\
\n\
\t\tif (!Existing) {\n\
\t\t\treturn ProviderRegistrationRefused({\n\
\t\t\t\tKind: \"unknown\",\n\
\t\t\t\tCode: \"provider.registration.unknown\",\n\
\t\t\t\tFamily,\n\
\t\t\t\tKey,\n\
\t\t\t\tMessage: `provider registration '${Key}' for family '${Family}' is not registered`,\n\
\t\t\t});\n\
\t\t}\n\
\n\
\t\tif (Existing.Owner !== Owner) {\n\
\t\t\treturn ProviderRegistrationRefused({\n\
\t\t\t\tKind: \"not-owner\",\n\
\t\t\t\tCode: \"provider.registration.not-owner\",\n\
\t\t\t\tFamily,\n\
\t\t\t\tKey,\n\
\t\t\t\tExistingOwner: Existing.Owner,\n\
\t\t\t\tAttemptedOwner: Owner,\n\
\t\t\t\tMessage: `provider registration '${Key}' for family '${Family}' is owned by '${Existing.Owner}', not '${Owner}'`,\n\
\t\t\t});\n\
\t\t}\n\
\n\
\t\tthis.Entries.delete(Slot);\n\
\n\
\t\tthis.Generation += 1;\n\
\n\
\t\treturn ProviderRegistrationAccepted({\n\
\t\t\tEntry: Existing,\n\
\t\t\tCreated: false,\n\
\t\t});\n\
\t}\n\
\n\
\tGet(Family: string, Key: string): ProviderRegistrationEntry | undefined {\n\
\t\treturn this.Entries.get(this.KeyOf(Family, Key));\n\
\t}\n\
\n\
\tOwner(Family: string, Key: string): string | undefined {\n\
\t\treturn this.Entries.get(this.KeyOf(Family, Key))?.Owner;\n\
\t}\n\
\n\
\tContains(Family: string, Key: string): boolean {\n\
\t\treturn this.Entries.has(this.KeyOf(Family, Key));\n\
\t}\n\
\n\
\tEntriesOf(Family: string): readonly ProviderRegistrationEntry[] {\n\
\t\treturn [...this.Entries.values()]\n\
\t\t\t.filter((Entry) => Entry.Family === Family)\n\
\t\t\t.sort((Left, Right) => (Left.Key < Right.Key ? -1 : Left.Key > Right.Key ? 1 : 0));\n\
\t}\n\
\n\
\tReleaseFamily(Family: string): readonly ProviderRegistrationEntry[] {\n\
\t\tconst Entries = this.EntriesOf(Family);\n\
\n\
\t\tfor (const Entry of Entries) this.Release(Family, Entry.Key);\n\
\n\
\t\treturn Entries;\n\
\t}\n\
\n\
\tClear(): number {\n\
\t\tconst Count = this.Entries.size;\n\
\n\
\t\tthis.Entries.clear();\n\
\n\
\t\tthis.Generation += 1;\n\
\n\
\t\treturn Count;\n\
\t}\n\
\n\
\tLen(): number {\n\
\t\treturn this.Entries.size;\n\
\t}\n\
\n\
\tIsEmpty(): boolean {\n\
\t\treturn this.Entries.size === 0;\n\
\t}\n\
\n\
\tCurrentGeneration(): number {\n\
\t\treturn this.Generation;\n\
\t}\n",
	);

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

		let mut Names:Vec<&'static str> = Vec::new();

		for Row in Rows {
			assert!(!Names.contains(&Row.Name));

			Names.push(Row.Name);
		}

		assert_eq!(Names.len(), 13);
	}

	#[test]
	fn RenderersAreDeterministicAndCarryEveryFamily() {
		let Rust = Render_Rust();

		let TypeScript = Render_TypeScript();

		assert_eq!(Rust, Render_Rust());

		assert_eq!(TypeScript, Render_TypeScript());

		for Row in Rows {
			assert!(Rust.contains(Row.Name));

			assert!(TypeScript.contains(Row.Name));
		}

		assert!(!Rust.contains("provider.registration.duplicate"));

		assert!(TypeScript.contains("provider.registration.duplicate"));
	}

	#[test]
	fn CheckedInProjectionsMatchTheRenderers() {
		let Banner = "// Generated by Common Build (v1); do not edit.\n";

		assert_eq!(
			include_str!("../Generated/ProviderRegistration.rs"),
			format!("{Banner}{}", Render_Rust())
		);

		assert_eq!(
			include_str!(
				"../../../TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts"
			),
			format!("{Banner}{}", Render_TypeScript())
		);
	}
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern<'a>(Pool:&mut Vec<&'a str>, Value:&'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}
use std::fmt::Write as _;
