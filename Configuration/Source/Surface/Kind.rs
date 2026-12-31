//! # Surface::Kind: the closed taxonomy of typed VS Code surfaces

/// The closed taxonomy of typed VS Code surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Enum {
	/// Public `vscode.d.ts` / `extHost.api.impl` extension API surface.
	ExtensionAPI,

	/// Extension-host to renderer `MainThread*` protocol methods and events.
	MainThreadProtocol,

	/// Host boundary IPC wires (`Common::IPC::Channel`, Tauri IPC, gRPC).
	HostBoundaryIPC,

	/// Workbench/main-process services (`vs/platform/*`, `vs/workbench/services/*`).
	WorkbenchService,

	/// Contributions: commands, menus, keybindings, context keys, views, themes,
	/// languages, grammars, snippets and debuggers.
	Contribution,

	/// Provider registrations (language features, diagnostics, SCM, debug,
	/// tasks, comments, notebooks, chat, terminals, tests, webviews).
	Provider,

	/// Per-object handles (status items, commands, webviews, terminals, tests,
	/// debug sessions, language providers, diagnostics, decorations, tasks,
	/// comments, notebooks, chat).
	ObjectHandle,

	/// Durable state: configuration, storage, secrets, persistence, context
	/// keys and `StateAuthority` rows.
	State,

	/// User-visible effects: edits, dialogs, toasts, commands, saves, diffs
	/// and webviews.
	Effect,

	/// Stock TypeScript UI/editor local-only surfaces (no transport).
	UserInterfaceLocalOnly,

	/// Compile-time build derivations (Rest facts -> Maintain codegen ->
	/// typed projections and redb rows).
	BuildDerivation,

	/// External protocols: LSP, DAP, gRPC, HTTP, WebSocket and git CLI.
	ExternalProtocol,
}

impl Default for Enum {
	fn default() -> Self { Self::ExtensionAPI }
}

impl Enum {
	/// Every surface kind in stable taxonomy order.
	pub const ALL:&[Enum] = &[
		Enum::ExtensionAPI,
		Enum::MainThreadProtocol,
		Enum::HostBoundaryIPC,
		Enum::WorkbenchService,
		Enum::Contribution,
		Enum::Provider,
		Enum::ObjectHandle,
		Enum::State,
		Enum::Effect,
		Enum::UserInterfaceLocalOnly,
		Enum::BuildDerivation,
		Enum::ExternalProtocol,
	];

	/// Canonical surface-kind label; also the descriptor address prefix.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Enum::ExtensionAPI => "ExtensionAPI",
			Enum::MainThreadProtocol => "MainThreadProtocol",
			Enum::HostBoundaryIPC => "HostBoundaryIPC",
			Enum::WorkbenchService => "WorkbenchService",
			Enum::Contribution => "Contribution",
			Enum::Provider => "Provider",
			Enum::ObjectHandle => "ObjectHandle",
			Enum::State => "State",
			Enum::Effect => "Effect",
			Enum::UserInterfaceLocalOnly => "UserInterfaceLocalOnly",
			Enum::BuildDerivation => "BuildDerivation",
			Enum::ExternalProtocol => "ExternalProtocol",
		}
	}

	/// Parses the canonical surface-kind label.
	pub fn From_Str(Text:&str) -> Option<Self> {
		Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
	}

	/// Whether the kind crosses a process/transport boundary.
	pub const fn Is_Communication(self) -> bool {
		matches!(
			self,
			Enum::ExtensionAPI
				| Enum::MainThreadProtocol
				| Enum::HostBoundaryIPC
				| Enum::Provider
				| Enum::ExternalProtocol
				| Enum::Effect
		)
	}

	/// Whether the kind is a stock TypeScript local-only surface with no transport.
	pub const fn Is_Local_Only(self) -> bool {
		matches!(self, Enum::UserInterfaceLocalOnly)
	}
}
