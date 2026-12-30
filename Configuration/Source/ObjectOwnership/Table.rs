//! # Common::ObjectOwnership::Table: the one authored per-object ownership family table
//!
//! ## Contract
//!
//! - `Rows`: the only authored list of owned object families (status item ids,
//!   SCM provider ids/handles, command ids, webview/terminal/test/debug handles
//!   and language provider handles). Each row names its id shape, registration
//!   policy, disposal policy, owner class, authority, runtime registries, DOM
//!   prefix and DOM attribute.
//! - The runtime registries named by each row are the existing owners of the
//!   object payloads; the generated Rust and TypeScript projections and the
//!   `object-ownership` validator derive from this table and verify every
//!   runtime registry path and symbol exists.
//! - `MUST` pass `Validate::Table`; duplicate families, symbols or DOM
//!   prefixes, ambiguous prefixes, missing families and missing runtime
//!   registries are refused.
//!
//! ## Limits
//!
//! - Static contract only; runtime object ownership lives in
//!   `Hosted::Object::Registry::Registry` (Rust) and the generated TypeScript
//!   audit helpers plus the TypeScript registry mirror.
//! - The SCM row records the stock renderer contract: Mountain no longer
//!   mirrors SCM provider state (the single-owner closure removed Mountain SCM
//!   replay providers); only the stock MainThreadSCM provider ids and the
//!   native git data side effects remain.

use super::{
	Disposal::Enum as Disposal,
	Family::Enum as Family,
	IDShape::Enum as IDShape,
	OwnerRole::Enum as OwnerRole,
	Registration::Enum as Registration,
	Row::{Row, Runtime_Registry},
};

const StatusItem_Registries:&[Runtime_Registry] = &[
	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers.rs",

		Symbol:"ActiveStatusBarItems",

		Role:"authoritative status bar entry map declaration",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/Environment/Interface/StatusBarProvider/EntryManagement/SetStatusBarEntryImpl.rs",

		Symbol:"ActiveStatusBarItems",

		Role:"status bar entry upsert path",
	},

	Runtime_Registry {

		Path:"Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",

		Symbol:"MessageAccessors",

		Role:"transient status message accessor mirror",
	},
];

const SCMProvider_Registries:&[Runtime_Registry] = &[
	Runtime_Registry {

		Path:"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",

		Symbol:"MainThreadSCMShape",

		Role:"stock renderer SCM ownership rows",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Test/App/FunctionalSmoke.mjs",

		Symbol:"orphanDomSCMHandles",

		Role:"SCM DOM handle orphan audit probe",
	},
];

const Command_Registries:&[Runtime_Registry] = &[
	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Generated/Rest/Commands.rs",

		Symbol:"pub const ALL",

		Role:"generated full command catalogue",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",

		Symbol:"CONTRIBUTION_COMMANDS",

		Role:"generated runtime command gateway rows",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/Command/Registry.rs",

		Symbol:"Contribution_Command_Of",

		Role:"runtime command gateway lookup",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/Command/Bootstrap/Registration/RegisterNativeCommands.rs",

		Symbol:"RouteHandlers",

		Role:"native command registration path",
	},
];

const Webview_Registries:&[Runtime_Registry] = &[
	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewState.rs",

		Symbol:"ActiveWebviews",

		Role:"webview state map keyed by webview handle",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Contract/ImplWebviewProvider.rs",

		Symbol:"Webviews.Contains",

		Role:"webview handle existence check",
	},
];

const Terminal_Registries:&[Runtime_Registry] = &[
	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals.rs",

		Symbol:"ActiveTerminals",

		Role:"terminal state map keyed by terminal id",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider.rs",

		Symbol:"TerminalState",

		Role:"terminal provider lifecycle owner",
	},
];

const Test_Registries:&[Runtime_Registry] = &[
	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/Contract/ImplTesting.rs",

		Symbol:"TestFollowupProviders",

		Role:"test followup provider handles",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider.rs",

		Symbol:"CreateTestRun",

		Role:"test run handle minting",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Testing/TestingState.rs",

		Symbol:"NextRunID",

		Role:"test run id counter and run registry",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/ServiceState.rs",

		Symbol:"TestFollowupProviders",

		Role:"shared test followup provider registry",
	},
];

const Debug_Registries:&[Runtime_Registry] = &[
	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState.rs",

		Symbol:"DebugAdapterHandles",

		Role:"debug session, adapter handle and breakpoint state maps",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState/RegisterDebugConfigurationProvider.rs",

		Symbol:"ProviderHandle",

		Role:"debug configuration provider handle registration",
	},
];

const LanguageProvider_Registries:&[Runtime_Registry] = &[
	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration.rs",

		Symbol:"LanguageProviders",

		Role:"language provider state map keyed by u32 handle",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration/RegisterProvider.rs",

		Symbol:"RegisterProvider",

		Role:"language provider registration path",
	},

	Runtime_Registry {

		Path:"Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Registration/RegisterProvider.rs",

		Symbol:"RegisterProvider",

		Role:"language feature provider registration path",
	},
];

/// The one authored per-object ownership family table.
pub const Rows:&[Row] = &[
	Row {

		Family:Family::StatusItem,

		Symbol:"StatusItem",

		ID_Shape:IDShape::StableIdentifier,

		Registration:Registration::Upsert,

		Disposal:Disposal::Explicit,

		Owner_Role:OwnerRole::Extension,

		Authority:"Mountain/StatusBarProvider + Sky/InstallStatusbar (stock renderer owns native entries)",

		Runtime_Registries:StatusItem_Registries,

		Dom_Prefix:"status.",

		Dom_Attribute:"id",

		Docs:"Status bar entry id and transient status message id; extension entries upsert by id, transient messages are owned by Mountain/Vine.",
	},

	Row {

		Family:Family::SCMProvider,

		Symbol:"SCMProvider",

		ID_Shape:IDShape::NumericHandle,

		Registration:Registration::Exclusive,

		Disposal:Disposal::SessionScope,

		Owner_Role:OwnerRole::StockRenderer,

		Authority:"Stock renderer MainThreadSCM + git extension provider",

		Runtime_Registries:SCMProvider_Registries,

		Dom_Prefix:"scm",

		Dom_Attribute:"id",

		Docs:"SCM provider handle rendered as scm<handle>; stock MainThreadSCM owns providers, Mountain keeps only native git data side effects.",
	},

	Row {

		Family:Family::Command,

		Symbol:"Command",

		ID_Shape:IDShape::StableIdentifier,

		Registration:Registration::Exclusive,

		Disposal:Disposal::OwnerScope,

		Owner_Role:OwnerRole::Extension,

		Authority:"Common/Rest ContributionRegistry + Mountain Command/Registry",

		Runtime_Registries:Command_Registries,

		Dom_Prefix:"command.",

		Dom_Attribute:"data-command-id",

		Docs:"Command id from generated contribution rows plus native and extension registrations; duplicate ids are refused by the ledger and the command-id uniqueness gate.",
	},

	Row {

		Family:Family::Webview,

		Symbol:"Webview",

		ID_Shape:IDShape::StableIdentifier,

		Registration:Registration::Exclusive,

		Disposal:Disposal::Explicit,

		Owner_Role:OwnerRole::Extension,

		Authority:"Mountain/WebviewProvider + WebviewState",

		Runtime_Registries:Webview_Registries,

		Dom_Prefix:"webview-",

		Dom_Attribute:"id",

		Docs:"Webview panel or view handle; one owner per handle, disposed with the panel.",
	},

	Row {

		Family:Family::Terminal,

		Symbol:"Terminal",

		ID_Shape:IDShape::NumericHandle,

		Registration:Registration::Exclusive,

		Disposal:Disposal::Explicit,

		Owner_Role:OwnerRole::Extension,

		Authority:"Mountain/TerminalProvider + Terminals TerminalState",

		Runtime_Registries:Terminal_Registries,

		Dom_Prefix:"terminal-",

		Dom_Attribute:"id",

		Docs:"Terminal instance id minted by TerminalState.GetNextTerminalIdentifier; one owner per instance, disposed on exit.",
	},

	Row {

		Family:Family::Test,

		Symbol:"Test",

		ID_Shape:IDShape::Mixed,

		Registration:Registration::Exclusive,

		Disposal:Disposal::Explicit,

		Owner_Role:OwnerRole::Extension,

		Authority:"Mountain/TestProvider + MainThread.Testing",

		Runtime_Registries:Test_Registries,

		Dom_Prefix:"test-",

		Dom_Attribute:"id",

		Docs:"Test controller id, test-run-<N> run handle and followup provider handle; one owner per controller and run.",
	},

	Row {

		Family:Family::Debug,

		Symbol:"Debug",

		ID_Shape:IDShape::Mixed,

		Registration:Registration::Exclusive,

		Disposal:Disposal::Explicit,

		Owner_Role:OwnerRole::Extension,

		Authority:"Mountain/DebugState + DebugProvider",

		Runtime_Registries:Debug_Registries,

		Dom_Prefix:"debug-",

		Dom_Attribute:"id",

		Docs:"Debug session id, adapter handle, configuration provider handle and breakpoint id; one owner per session and provider handle.",
	},

	Row {

		Family:Family::LanguageProvider,

		Symbol:"LanguageProvider",

		ID_Shape:IDShape::NumericHandle,

		Registration:Registration::Exclusive,

		Disposal:Disposal::OwnerScope,

		Owner_Role:OwnerRole::Extension,

		Authority:"Mountain/ExtensionState ProviderRegistration + LanguageFeatureProvider",

		Runtime_Registries:LanguageProvider_Registries,

		Dom_Prefix:"language-",

		Dom_Attribute:"id",

		Docs:"Language provider handle minted by ExtensionRegistry.GetNextProviderHandle and stored in ProviderRegistration; unregister or extension deactivation disposes the handle.",
	},
];
