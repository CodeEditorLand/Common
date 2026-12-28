//! # ProviderRegistration: generated typed provider-registration adapters
//!
//! Projected from `Common::Provider::Registration` by Common's build script;
//! consume through `Common::Generated::ProviderRegistration`. Do not edit by
//! hand.

/// Schema identifier stamped into the projections.
pub const Schema:&str = "Land.ProviderRegistration/1";

/// Projection version.
pub const Version:&str = "1.0.0";

/// Family of provider registrations.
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

	/// Canonical family name.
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

/// One authored provider-registration family row.
pub struct Row {
	pub Family:Family,

	pub Name:&'static str,

	pub Key_Kind:Key_Kind,

	pub Selector:bool,

	pub Owner:&'static str,

	pub Storage:&'static str,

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

/// Typed provider-registration broker over the authored family table.
#[derive(Clone, Debug)]
pub struct Provider_Registration {
	Broker:Arc<Broker>,
}

impl Provider_Registration {
	/// Creates an empty broker.
	pub fn New() -> Self { Self { Broker:Arc::new(Broker::New()) } }

	/// Removes every registration and returns how many were removed.
	pub fn Clear(&self) -> usize { self.Broker.Clear() }

	/// Current registration generation.
	pub fn Generation(&self) -> u64 { self.Broker.Generation() }

	/// Number of registrations across every family.
	pub fn Len(&self) -> usize { self.Broker.Len() }

	/// Whether the broker holds no registrations.
	pub fn Is_Empty(&self) -> bool { self.Broker.Is_Empty() }

	/// Registers a new key; an existing key is refused with a typed diagnostic.
	pub fn Register(&self, Family:Family, Key:Key, Owner:&str) -> Result<Outcome, Refusal> {
		let Row = Family.Row();

		if Key.Kind() != Row.Key_Kind {
			return Err(Refusal::Key_Kind(Row.Name, &Key, Row.Key_Kind));
		}

		self.Broker.Register(Row.Name, Key, Owner)
	}

	/// Replaces a registration owned by the same owner, or inserts a new one.
	pub fn Replace(&self, Family:Family, Key:Key, Owner:&str) -> Result<Outcome, Refusal> {
		let Row = Family.Row();

		if Key.Kind() != Row.Key_Kind {
			return Err(Refusal::Key_Kind(Row.Name, &Key, Row.Key_Kind));
		}

		self.Broker.Replace(Row.Name, Key, Owner)
	}

	/// Removes a key without an owner check; used by the owning state on teardown.
	pub fn Release(&self, Family:Family, Key:Key) -> Option<Entry> {
		self.Broker.Release(Family.Row().Name, &Key)
	}

	/// Removes a key when `Owner` holds it.
	pub fn Unregister(&self, Family:Family, Key:Key, Owner:&str) -> Result<Entry, Refusal> {
		let Row = Family.Row();

		if Key.Kind() != Row.Key_Kind {
			return Err(Refusal::Key_Kind(Row.Name, &Key, Row.Key_Kind));
		}

		self.Broker.Unregister(Row.Name, &Key, Owner)
	}

	/// Returns the registration under the key.
	pub fn Get(&self, Family:Family, Key:Key) -> Option<Entry> {
		self.Broker.Get(Family.Row().Name, &Key)
	}

	/// Returns the owner of the key.
	pub fn Owner(&self, Family:Family, Key:Key) -> Option<String> {
		self.Broker.Owner(Family.Row().Name, &Key)
	}

	/// Reports whether the key is registered.
	pub fn Contains(&self, Family:Family, Key:Key) -> bool {
		self.Broker.Contains(Family.Row().Name, &Key)
	}

	/// Returns every registration of the family in ascending key order.
	pub fn Entries(&self, Family:Family) -> Vec<Entry> {
		self.Broker.Entries(Family.Row().Name)
	}

	/// Releases every registration of the family; used by state teardown.
	pub fn Release_Family(&self, Family:Family) -> Vec<Entry> {
		let Name = Family.Row().Name;

		let Entries = self.Broker.Entries(Name);

		for Entry in &Entries {
			let _ = self.Broker.Release(Name, &Entry.Key);
		}

		Entries
	}

	/// Registers a `languageFeatures` key; a duplicate is refused.
	pub fn Register_LanguageFeature(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"languageFeatures", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `languageFeatures` key owned by the same owner.
	pub fn Replace_LanguageFeature(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"languageFeatures", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `languageFeatures` key without an owner check.
	pub fn Release_LanguageFeature(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"languageFeatures", Key::Identifier(ID.to_string()))
	}

	/// Removes a `languageFeatures` key when `Owner` holds it.
	pub fn Unregister_LanguageFeature(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"languageFeatures", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `diagnostics` key; a duplicate is refused.
	pub fn Register_Diagnostic(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"diagnostics", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `diagnostics` key owned by the same owner.
	pub fn Replace_Diagnostic(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"diagnostics", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `diagnostics` key without an owner check.
	pub fn Release_Diagnostic(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"diagnostics", Key::Identifier(ID.to_string()))
	}

	/// Removes a `diagnostics` key when `Owner` holds it.
	pub fn Unregister_Diagnostic(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"diagnostics", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `decorations` key; a duplicate is refused.
	pub fn Register_Decoration(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"decorations", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `decorations` key owned by the same owner.
	pub fn Replace_Decoration(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"decorations", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `decorations` key without an owner check.
	pub fn Release_Decoration(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"decorations", Key::Identifier(ID.to_string()))
	}

	/// Removes a `decorations` key when `Owner` holds it.
	pub fn Unregister_Decoration(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"decorations", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `sourceControlManagement` key; a duplicate is refused.
	pub fn Register_SourceControl(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"sourceControlManagement", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `sourceControlManagement` key owned by the same owner.
	pub fn Replace_SourceControl(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"sourceControlManagement", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `sourceControlManagement` key without an owner check.
	pub fn Release_SourceControl(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"sourceControlManagement", Key::Identifier(ID.to_string()))
	}

	/// Removes a `sourceControlManagement` key when `Owner` holds it.
	pub fn Unregister_SourceControl(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"sourceControlManagement", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `quickDiff` key; a duplicate is refused.
	pub fn Register_QuickDiff(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"quickDiff", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `quickDiff` key owned by the same owner.
	pub fn Replace_QuickDiff(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"quickDiff", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `quickDiff` key without an owner check.
	pub fn Release_QuickDiff(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"quickDiff", Key::Identifier(ID.to_string()))
	}

	/// Removes a `quickDiff` key when `Owner` holds it.
	pub fn Unregister_QuickDiff(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"quickDiff", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `tests` key; a duplicate is refused.
	pub fn Register_Test(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"tests", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `tests` key owned by the same owner.
	pub fn Replace_Test(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"tests", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `tests` key without an owner check.
	pub fn Release_Test(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"tests", Key::Identifier(ID.to_string()))
	}

	/// Removes a `tests` key when `Owner` holds it.
	pub fn Unregister_Test(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"tests", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `debug` key; a duplicate is refused.
	pub fn Register_Debug(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"debug", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `debug` key owned by the same owner.
	pub fn Replace_Debug(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"debug", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `debug` key without an owner check.
	pub fn Release_Debug(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"debug", Key::Identifier(ID.to_string()))
	}

	/// Removes a `debug` key when `Owner` holds it.
	pub fn Unregister_Debug(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"debug", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `webviews` key; a duplicate is refused.
	pub fn Register_Webview(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"webviews", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `webviews` key owned by the same owner.
	pub fn Replace_Webview(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"webviews", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `webviews` key without an owner check.
	pub fn Release_Webview(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"webviews", Key::Identifier(ID.to_string()))
	}

	/// Removes a `webviews` key when `Owner` holds it.
	pub fn Unregister_Webview(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"webviews", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `terminals` key; a duplicate is refused.
	pub fn Register_Terminal(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"terminals", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `terminals` key owned by the same owner.
	pub fn Replace_Terminal(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"terminals", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `terminals` key without an owner check.
	pub fn Release_Terminal(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"terminals", Key::Identifier(ID.to_string()))
	}

	/// Removes a `terminals` key when `Owner` holds it.
	pub fn Unregister_Terminal(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"terminals", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `tasks` key; a duplicate is refused.
	pub fn Register_Task(&self, Handle:u64, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"tasks", Key::Handle(Handle), Owner)
	}

	/// Replaces a `tasks` key owned by the same owner.
	pub fn Replace_Task(&self, Handle:u64, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"tasks", Key::Handle(Handle), Owner)
	}

	/// Removes a `tasks` key without an owner check.
	pub fn Release_Task(&self, Handle:u64) -> Option<Entry> {
		self.Release(Family::"tasks", Key::Handle(Handle))
	}

	/// Removes a `tasks` key when `Owner` holds it.
	pub fn Unregister_Task(&self, Handle:u64, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"tasks", Key::Handle(Handle), Owner)
	}

	/// Registers a `comments` key; a duplicate is refused.
	pub fn Register_Comment(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"comments", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `comments` key owned by the same owner.
	pub fn Replace_Comment(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"comments", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `comments` key without an owner check.
	pub fn Release_Comment(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"comments", Key::Identifier(ID.to_string()))
	}

	/// Removes a `comments` key when `Owner` holds it.
	pub fn Unregister_Comment(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"comments", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `notebooks` key; a duplicate is refused.
	pub fn Register_Notebook(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"notebooks", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `notebooks` key owned by the same owner.
	pub fn Replace_Notebook(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"notebooks", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `notebooks` key without an owner check.
	pub fn Release_Notebook(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"notebooks", Key::Identifier(ID.to_string()))
	}

	/// Removes a `notebooks` key when `Owner` holds it.
	pub fn Unregister_Notebook(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"notebooks", Key::Identifier(ID.to_string()), Owner)
	}

	/// Registers a `chat` key; a duplicate is refused.
	pub fn Register_Chat(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Register(Family::"chat", Key::Identifier(ID.to_string()), Owner)
	}

	/// Replaces a `chat` key owned by the same owner.
	pub fn Replace_Chat(&self, ID:&str, Owner:&str) -> Result<Outcome, Refusal> {
		self.Replace(Family::"chat", Key::Identifier(ID.to_string()), Owner)
	}

	/// Removes a `chat` key without an owner check.
	pub fn Release_Chat(&self, ID:&str) -> Option<Entry> {
		self.Release(Family::"chat", Key::Identifier(ID.to_string()))
	}

	/// Removes a `chat` key when `Owner` holds it.
	pub fn Unregister_Chat(&self, ID:&str, Owner:&str) -> Result<Entry, Refusal> {
		self.Unregister(Family::"chat", Key::Identifier(ID.to_string()), Owner)
	}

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
