//! # IPC::SkyEvent: the Mountain -> Sky/Wind event registry
//!
//! ## Contract
//!
//! - `DefineSkyEvents!` expands the variant -> wire table into `Enum` and its
//!   `Name`, `AsStr`, `All`, `Display` and `FromStr` implementations through
//!   the shared `IPC::Wire::DefineWireEnum!` generator.
//! - `DefineSkyEvents!` also emits one Rust constant per wire in `Wire`
//!   (`Wire::<Variant>: &'static str`) and the typed `Enum::Emit(Payload,
//!   Sink)` helper, which hands the event's wire and payload to the sink.
//!   `Enum::Wire()` links each enum variant to its generated constant by an
//!   exhaustive match, so a new table row cannot omit its constant.
//! - `Enum::All() -> &'static [Self]` returns the events in declaration order
//!   (mechanism: `DefineSkyEvents!` macro).
//! - `MUST` prefix every wire with `sky://` and keep every wire unique
//!   (mechanism: `EveryWireStartsWithSkyScheme` and `UniqueWireStrings` tests).
//! - Refuses an unknown wire string: `FromStr` returns `Err(String)` naming the
//!   wire (mechanism: `match` in `FromStr`).
//!
//! ## Limits
//!
//! - Does not validate the TypeScript mirror at run time; the
//!   `RustAndTypeScriptTablesAgree` test reports `NotEvaluated` when the Wind
//!   sibling is absent.
//!
//! Because: the generator is shared in `IPC::Wire`; the local macro keeps the
//! table under the name the source extractors read.

/// Generates `Enum` and its wire impls through the shared `IPC::Wire` macro.
macro_rules! DefineSkyEvents {

	($($Variant:ident => $Wire:literal,)* $(,)?) => {

		crate::DefineWireEnum! {
			Doc = "Enumerated Mountain to Sky/Wind event identifiers.",

			From = Some("unknown Sky event: {}"),

			$($Variant => $Wire,)*
		}

		/// One generated Rust constant per Sky event wire.
		pub mod Wire {
			$(
				#[doc = concat!("`", $Wire, "`")]
				pub const $Variant:&str = $Wire;
			)*
		}

		impl Enum {
			/// The generated `Wire` constant for this event.
			pub const fn Wire(&self) -> &'static str {
				match self {
					$(Self::$Variant => Wire::$Variant,)*
				}
			}

			/// Emit this event through a caller-supplied sink as
			/// `(wire, payload)`.
			pub fn Emit<Payload, Sink>(&self, Payload:Payload, Sink:Sink)

			where
				Sink:FnOnce(&'static str, Payload),

			{
				Sink(self.Wire(), Payload);
			}
		}
	};
}

DefineSkyEvents! {

	// Provenance note: `SkyChannels.ts` `EmittedFrom` is a syntactic scan of
	// every `.emit("sky://...")` site plus resolved helper callers. The legacy,
	// unreachable typed gRPC handlers under
	// `Element/Mountain/Configuration/Source/RPC/CocoonService/` (`Auth`,
	// `Debug`, `FileSystem`, `Output`, `SCM`, `Task`, `Terminal`, `TreeView`,
	// `Window`, `Workspace`) carry `//! ## Legacy` and are excluded from that
	// scan (`Vine.proto`'s `CocoonService` exposes only the four generic RPCs).
	// Every wire below has a live emitter; the dead `sky://task/execute` and
	// `sky://task/terminate` wires were removed.

	// --- Configuration ---
	ConfigurationChanged                          => "sky://configuration/changed",

	// --- Debug ---
	DebugDAPMessage                               => "sky://debug/dap-message",

	DebugRegister                                 => "sky://debug/register",

	DebugStart                                    => "sky://debug/start",

	DebugStop                                     => "sky://debug/stop",

	// --- Decorations ---
	// Fired when an extension calls `editor.setDecorations(type, ranges)`.
	// Payload: `{ decorationTypeKey, uri, rangesOrOptions }`.
	// Sky listener applies to Monaco via ICodeEditorService.
	DecorationSetRanges                           => "sky://decoration/set-ranges",

	// Fired when an extension's file-decoration provider raises
	// `onDidChangeFileDecorations`; Cocoon relays it as
	// `MainThreadDecorationsShape.$onDidChange(handle, resources)`.
	// Payload: `{ handle, resources }` where `resources` is an array of
	// URI components, or `null` to refresh every decoration.
	// Sky listener fires the `IDecorationsService` provider's `onDidChange`.
	DecorationsChanged                            => "sky://decorations/changed",

	// --- Diagnostics ---
	DiagnosticsChanged                            => "sky://diagnostics/changed",

	// --- CustomEditor ---
	CustomEditorSaved                             => "sky://customEditor/saved",

	// --- Dialog ---
	DialogOpen                                    => "sky://dialog/open",

	DialogSave                                    => "sky://dialog/save",

	// --- Documents ---
	DocumentsOpen                                 => "sky://documents/open",

	DocumentsRenamed                              => "sky://documents/renamed",

	DocumentsSaved                                => "sky://documents/saved",

	// --- Editor ---
	EditorApplyEdits                              => "sky://editor/applyEdits",

	// Fired when an extension calls `editor.edit(editBuilder => { ... })`.
	// Payload: `{ uri, edits: [{ range, text }] }`.
	EditorApplyTextEdits                          => "sky://editor/apply-text-edits",

	EditorOpenDocument                            => "sky://editor/openDocument",

	EditorSaveAll                                 => "sky://editor/saveAll",

	// Fired by `MainThreadEditors` `closeTab` after the mirror drops the tabs.
	// Payload: `{ preserveFocus, tabIds, tabs: [{ id, groupId, index, uri }] }`.
	// Sky closes the live workbench tabs through `IEditorGroupsService`.
	EditorTabClose                                => "sky://editor/tab-close",

	// Fired by `MainThreadEditors` `closeGroup` after the mirror drops every
	// tab of the group. Payload: `{ preserveFocus, groupIds, groups: [{ id,
	// index }] }`. Sky closes all editors and removes the emptied group.
	EditorTabGroupClose                           => "sky://editor/tab-group-close",

	// Fired by Sky when a text editor becomes visible (tab activated).
	// Payload: `{ uri, viewColumn, selections }`.
	EditorActiveChanged                           => "sky://editor/active-changed",

	// `editor.revealRange(range, revealType)` - scroll Monaco to the range.
	// Payload: `{ uri, range, revealType }`.
	EditorRevealRange                             => "sky://editor/revealRange",

	// Fired by `MainThreadEditors` after `createEditorInset` stores an inset.
	// Payload: `{ editorId, extensionId, extensionLocation, handle, height,
	// html, line, options, uri }`.
	EditorInsetCreated                            => "sky://editor/inset-created",

	// Fired by `MainThreadEditors` only when `disposeEditorInset` removes an
	// existing inset. Payload: `{ handle }`.
	EditorInsetDisposed                           => "sky://editor/inset-disposed",

	// Fired by `MainThreadEditors` when `postMessage` updates an inset.
	// Payload: `{ handle, message }`.
	EditorInsetMessage                            => "sky://editor/inset-message",

	// Fired by `MainThreadEditors` when `setHtml` updates an inset.
	// Payload: `{ handle, html }`.
	EditorInsetSetHTML                            => "sky://editor/inset-set-html",

	// Fired by `MainThreadEditors` when `setOptions` updates an inset.
	// Payload: `{ handle, options }`.
	EditorInsetSetOptions                         => "sky://editor/inset-set-options",

	// --- Extensions ---
	ExtensionsInstalled                           => "sky://extensions/installed",

	ExtensionsUninstalled                         => "sky://extensions/uninstalled",

	// --- ExtHost ---
	ExtHostDebugClose                             => "sky://exthost/debug-close",

	ExtHostDebugReload                            => "sky://exthost/debug-reload",

	// --- Input ---
	// Fired by `WindowProvider` when `HideQuickInput` hides an input-box
	// session. Payload: `{ id, sessionId, type, visible: false, dispose }`.
	InputBoxHide                                  => "sky://input-box/hide",

	InputBoxShow                                  => "sky://input-box/show",

	// --- Language ---
	// Fired by Mountain's Cocoon GenericRequest language round-trips; Sky's
	// `MainThreadLanguages` replies with `{ tokens, colorMap }` (compute) or
	// `{ type, range }` (tokens at position).
	LanguageComputeFullSyntaxHighlighting         => "sky://language/computeFullSyntaxHighlighting",

	LanguageConfigure                             => "sky://language/configure",

	LanguageTokensAtPosition                      => "sky://language/tokensAtPosition",

	LanguagesSetDocumentLanguage                  => "sky://languages/setDocumentLanguage",

	// --- Lifecycle ---
	LifecyclePhaseChanged                         => "sky://lifecycle/phaseChanged",

	LifecycleWillShutdown                         => "sky://lifecycle/willShutdown",

	// --- Native ---
	NativeOpenExternal                            => "sky://native/openExternal",

	// --- Notifications ---
	NotificationProgressBegin                     => "sky://notification/progress-begin",

	NotificationProgressEnd                       => "sky://notification/progress-end",

	NotificationProgressUpdate                    => "sky://notification/progress-update",

	NotificationShow                              => "sky://notification/show",

	// --- Output ---
	OutputAppend                                  => "sky://output/append",

	OutputClear                                   => "sky://output/clear",

	OutputCreate                                  => "sky://output/create",

	OutputDispose                                 => "sky://output/dispose",

	OutputHide                                    => "sky://output/hide",

	OutputReplace                                 => "sky://output/replace",

	OutputReveal                                  => "sky://output/reveal",

	OutputShow                                    => "sky://output/show",

	// --- Progress ---
	ProgressBegin                                 => "sky://progress/begin",

	ProgressComplete                              => "sky://progress/complete",

	ProgressEnd                                   => "sky://progress/end",

	ProgressReport                                => "sky://progress/report",

	ProgressStart                                 => "sky://progress/start",

	ProgressUpdate                                => "sky://progress/update",

	// --- QuickPick ---
	// Fired by `WindowProvider` when `HideQuickInput` hides a quick-pick
	// session. Payload: `{ id, sessionId, type, visible: false, dispose }`.
	QuickPickHide                                 => "sky://quickpick/hide",

	QuickPickShow                                 => "sky://quickpick/show",

	// --- Source Control ---
	SCMGroupChanged                               => "sky://scm/group/changed",

	SCMProviderAdded                              => "sky://scm/provider/added",

	SCMProviderChanged                            => "sky://scm/provider/changed",

	SCMProviderRemoved                            => "sky://scm/provider/removed",

	SCMRegister                                   => "sky://scm/register",

	SCMUpdateGroup                                => "sky://scm/updateGroup",

	// Main-thread SCM operations without a dedicated channel; Sky answers on
	// the same wire (round-trip request).
	SCMCommand                                    => "sky://scm/command",

	// --- Status bar ---
	// Canonical prefix is `sky://statusbar/` (no hyphen). The earlier
	// `sky://status-bar/message` channel was an accidental fork produced by
	// a separate emit site and has been consolidated onto
	// `sky://statusbar/set-message`.
	StatusBarCreate                               => "sky://statusbar/create",

	StatusBarDispose                              => "sky://statusbar/dispose",

	StatusBarDisposeEntry                         => "sky://statusbar/dispose-entry",

	StatusBarDisposeMessage                       => "sky://statusbar/dispose-message",

	StatusBarSetEntry                             => "sky://statusbar/set-entry",

	StatusBarSetMessage                           => "sky://statusbar/set-message",

	StatusBarUpdate                               => "sky://statusbar/update",

	// --- Terminal ---
	// `sky://terminal/closed` and `sky://terminal/opened` were removed: live
	// dispatch routes only `terminal.sendText|show|hide|dispose`, and
	// `TerminalLifecycle`'s dynamic suffix cannot reach closed/opened. Terminal
	// open/close reaches the workbench through the Cocoon reverse
	// `$acceptTerminalOpened`/`$acceptTerminalClosed` callbacks.

	TerminalCreate                                => "sky://terminal/create",

	TerminalData                                  => "sky://terminal/data",

	TerminalExit                                  => "sky://terminal/exit",

	TerminalHide                                  => "sky://terminal/hide",

	TerminalProcessID                             => "sky://terminal/processId",

	TerminalPropertyChanged                       => "sky://terminal/property-changed",

	// Replay history for a live reattach or a revived terminal. Payload:
	// `{ id, event: { events: [{ cols, rows, data }], commands } }`, consumed
	// by Wind's `localPty.onProcessReplay` bridge row.
	TerminalReplay                                => "sky://terminal/replay",

	TerminalResize                                => "sky://terminal/resize",

	TerminalShow                                  => "sky://terminal/show",

	// --- Test ---
	TestRegistered                                => "sky://test/registered",

	TestRunStarted                                => "sky://test/run-started",

	TestRunStatusChanged                          => "sky://test/run-status-changed",

	// --- Theme ---
	ThemeChange                                   => "sky://theme/change",

	// --- Tree view ---
	// Canonical prefix is `sky://tree-view/` (kebab-case). The earlier
	// `sky://treeView/register` camelCase channel was a parallel emission
	// from `CocoonService/TreeView.rs`; it has been collapsed into
	// `TreeViewCreate`, which every handler already subscribes to.
	TreeViewCreate                                => "sky://tree-view/create",

	TreeViewDispose                               => "sky://tree-view/dispose",

	TreeViewNodeExpanded                          => "sky://tree-view/node-expanded",

	TreeViewRefresh                               => "sky://tree-view/refresh",

	// `MainThreadTreeViewsShape/$resolveDropFileData` -> Sky reads the file
	// bytes retained for a tree drop request and answers `{ buffer: base64 }`
	// or `null`.
	TreeViewResolveDropFileData                   => "sky://tree-view/resolveDropFileData",

	TreeViewRestoreState                          => "sky://tree-view/restore-state",

	TreeViewReveal                                => "sky://tree-view/reveal",

	TreeViewSelectionChanged                      => "sky://tree-view/selection-changed",

	TreeViewSetBadge                              => "sky://tree-view/set-badge",

	TreeViewSetMessage                            => "sky://tree-view/set-message",

	TreeViewSetTitle                              => "sky://tree-view/set-title",

	// --- UI ---
	// The live quick-input channels are `InputBoxShow` and `QuickPickShow`
	// (and their `InputBoxHide`/`QuickPickHide` hide/dispose companions)
	// declared earlier in this enum. The deprecated
	// `UIShow{InputBox,QuickPick}Request` aliases were removed: no emitter
	// or listener referenced them. `UIShowMessageRequest` stays because
	// `UserInterfaceProvider.rs` and `WindowUI.rs` still emit it and
	// `InstallUIRequests` still listens for it.
	UIShowMessageRequest                          => "sky://ui/show-message-request",

	// --- Virtual file system ---
	VFSFileChange                                 => "sky://vfs/fileChange",

	// --- Webview ---
	// Canonical form is kebab-case (`sky://webview/post-message`,
	// `sky://webview/set-html`). The `...CamelCase` aliases existed because
	// mod.rs emitted `sky://webview/postMessage` / `sky://webview/setHtml`
	// inline; those emit sites have been migrated to the enum so Sky only
	// ever sees the kebab-case form.
	WebviewCreate                                 => "sky://webview/create",

	WebviewCreated                                => "sky://webview/created",

	WebviewDispose                                => "sky://webview/dispose",

	WebviewDisposed                               => "sky://webview/disposed",

	WebviewMessage                                => "sky://webview/message",

	WebviewOptionsChanged                         => "sky://webview/options-changed",

	WebviewPostMessage                            => "sky://webview/post-message",

	WebviewRegisterSerializer                     => "sky://webview/registerSerializer",

	WebviewRevealed                               => "sky://webview/revealed",

	WebviewSetHTML                                => "sky://webview/set-html",

	WebviewFindInFrame                            => "sky://webview/findInFrame",

	WebviewStopFindInFrame                        => "sky://webview/stopFindInFrame",

	WebviewUnregisterSerializer                   => "sky://webview/unregisterSerializer",

	// --- Window ---
	WindowShowTextDocument                        => "sky://window/showTextDocument",

	// --- Workspace ---
	WorkSpaceApplyEdit                            => "sky://workspace/applyEdit",

	WorkSpacesChanged                             => "sky://workspaces/changed",

	// --- Emitted by Mountain outside the enum before ---
	// Every concrete `sky://` wire Mountain emits belongs here; derived by
	// comparing `Mountain/Configuration/Source` emit sites with this table.
	CommandExecute                                => "sky://command/execute",

	CommandRegister                               => "sky://command/register",

	CommandsExecuted                              => "sky://commands/executed",

	// --- Chat ---
	// Fired by `MainThreadChat`'s CreateEffect mirror; consumed by Sky's
	// `InstallChatAgents` bridge. Payloads: `{ handle, id, ... }` for agent
	// events, `{ requestId, chunks }` for progress and `{ requestId, kind }`
	// for anchor-resolve.
	ChatAgentRegistered                           => "sky://chat/agent-registered",

	ChatAgentUpdated                              => "sky://chat/agent-updated",

	ChatAgentUnregistered                         => "sky://chat/agent-unregistered",

	ChatAnchorResolve                             => "sky://chat/anchor-resolve",

	ChatProgress                                  => "sky://chat/progress",

	ChatProgressComplete                          => "sky://chat/progress-complete",

	// --- Tunnel ---
	// Fired by `MainThreadServices`' tunnel-provider effect when an extension
	// tunnel provider appears or disappears. Payload: `{ active, features }`.
	TunnelProviderChanged                         => "sky://tunnel/provider-changed",

	// --- AI settings search ---
	// Fired by `MainThreadLanguageModels` when an ext-host provider registers
	// or unregisters. Payload: `{ handle }`.
	AISettingsSearchProviderRegistered            => "sky://aiSettingsSearch/providerRegistered",

	AISettingsSearchProviderUnregistered          => "sky://aiSettingsSearch/providerUnregistered",

	// Fired when a provider returns a result. Payload: `{ handle, result }`.
	AISettingsSearchResult                        => "sky://aiSettingsSearch/result",

	// Fired after `startAiSettingsSearch` fans out to every provider.
	// Payload: `{ providers, query }`.
	AISettingsSearchStarted                       => "sky://aiSettingsSearch/started",

	// --- Comments ---
	// Fired by MainThreadServices' comment arms and by
	// `Environment/CommentsProvider.rs` after every controller, thread, view or
	// commenting-range mutation. Payload: `{ action, controllerHandle,
	// threadHandle, thread? }`.
	CommentsThreadsChanged                       => "sky://comments/threads-changed",

	// --- Notebook ---
	// Fired by MainThreadNotebooks after a notebook document is created/opened
	// (including a serializer-hydrated document). Payload: `{ uri, viewType,
	// cells?, metadata? }`.
	NotebookOpened                               => "sky://notebook/opened",

	// Fired by MainThreadNotebooks' close-notebook effect after the document,
	// its editors and its executions are evicted. Payload: `{ uri }`.
	NotebookClosed                               => "sky://notebook/closed",

	// Fired per cell after the status-bar providers are pulled for an opened
	// notebook. Payload: `{ cacheId, index, items, uri }`.
	NotebookCellStatusBar                        => "sky://notebook/cell-status-bar",

	// Fired by MainThreadNotebooks after a notebook editor's selections,
	// options or visible ranges change. Payload: `{ editorId, properties }`.
	NotebookEditorPropertiesChanged              => "sky://notebook/editor-properties-changed",

	// Fired by MainThreadNotebooks when a notebook document model changes.
	// Payload: `{ uri, versionId, dirty, rawEvents, newMetadata }`.
	NotebookDocumentChanged                      => "sky://notebook/document-changed",

	// Fired by MainThreadNotebooks' `addKernel` after a kernel controller is
	// stored. Payload: `{ handle, ...kernel data }` (`id`, `notebookType`,
	// `label`, `description`, `detail`, `supportedLanguages`, `extensionId`,
	// `extensionLocation`, `preloads`, `supportsInterrupt`,
	// `supportsExecutionOrder`, `hasVariableProvider`).
	NotebookKernelRegistered                     => "sky://notebook/kernel-registered",

	// Fired by MainThreadNotebooks' `updateKernel` with the merged kernel
	// plus `handle`. Payload: `{ handle, ...kernel data }`.
	NotebookKernelUpdated                        => "sky://notebook/kernel-updated",

	// Fired by MainThreadNotebooks' `removeKernel` after the kernel, its
	// messages and source actions are evicted. Payload: `{ handle }`.
	NotebookKernelRemoved                        => "sky://notebook/kernel-removed",

	// Fired by MainThreadNotebooks' `updateNotebookPriority` after the
	// kernel's notebook affinity map changes. Payload: `{ handle, uri,
	// priority }`.
	NotebookKernelAffinity                       => "sky://notebook/kernel-affinity",

	DebugBreakpointsChanged                       => "sky://debug/breakpointsChanged",

	DebugSessionEnd                               => "sky://debug/sessionEnd",

	DebugSessionStart                             => "sky://debug/sessionStart",

	DebugStopped                                  => "sky://debug/stopped",

	DiagnosticGetBootMarks                        => "sky://diagnostic/get-boot-marks",

	EditorDiff                                    => "sky://editor/diff",

	LanguageServerStatus                          => "sky://language/server-status",

	SCMRegisterGroup                              => "sky://scm/registerGroup",

	SearchProgress                                => "sky://search/progress",

	StorageChanged                                => "sky://storage/changed",

	TaskCompleted                                 => "sky://task/completed",

	TestPayload                                   => "sky://test/payload",

	TestsControllerCreated                        => "sky://tests/controller-created",

	TestsCoverage                                 => "sky://tests/coverage",

	TestsDiff                                     => "sky://tests/diff",

	TestsProfile                                  => "sky://tests/profile",

	TestsProfileRemoved                           => "sky://tests/profile-removed",

	TestsProfileUpdated                           => "sky://tests/profile-updated",

	TestsResult                                   => "sky://tests/result",

	TestsRunEnded                                 => "sky://tests/run-ended",

	TestsRunStarted                               => "sky://tests/run-started",

	TestsRunUpdated                               => "sky://tests/run-updated",

	TestsTaskFinished                             => "sky://tests/task-finished",

	TestsTaskStarted                              => "sky://tests/task-started",

	WebviewConfigurationUpdate                    => "sky://webview/configuration-update",

	WebviewKeybindingsUpdate                      => "sky://webview/keybindings-update",

	WebviewReady                                  => "sky://webview/ready",

	WebviewThemeUpdate                            => "sky://webview/theme-update",

	WindowCloseRequested                          => "sky://window/close-requested",

	WindowMaximizeChanged                         => "sky://window/maximize-changed",

	WorkspaceEnter                                => "sky://workspace/enter",

	WorkspaceSave                                 => "sky://workspace/save",

	WorkspaceSaveAll                              => "sky://workspace/saveAll",

	WorkspaceSaveAs                               => "sky://workspace/saveAs",

	WorkspaceTrustChanged                         => "sky://workspace/trustChanged",

	// --- Webview camelCase suffixes emitted by Mountain's Effect dispatcher ---
	// `Webview.rs` emits `format!("sky://webview/{Suffix}")` for these methods;
	// Sky's `InstallWebView` listens on the same camelCase wire.
	WebviewSetTitle                               => "sky://webview/setTitle",

	WebviewSetIconPath                            => "sky://webview/setIconPath",

	WebviewUpdateView                             => "sky://webview/updateView",

	WebviewSetOptions                             => "sky://webview/setOptions",

	WebviewRegisterView                           => "sky://webview/registerView",

	WebviewUnregisterView                         => "sky://webview/unregisterView",

	WebviewReveal                                 => "sky://webview/reveal",

	WebviewRegisterCustomEditor                   => "sky://webview/registerCustomEditor",

	WebviewUnregisterCustomEditor                 => "sky://webview/unregisterCustomEditor",

	// --- Vine notifications ---
	CommandUnregister                             => "sky://command/unregister",

	SCMUnregister                                 => "sky://scm/unregister",

	SecurityIncident                              => "sky://security/incident",

	// --- Dynamic suffixes Vine emits via DebugLifecycle/DecorationTypeLifecycle ---
	DebugAddBreakpoints                           => "sky://debug/addBreakpoints",

	DebugRemoveBreakpoints                        => "sky://debug/removeBreakpoints",

	DebugConsoleAppend                            => "sky://debug/consoleAppend",

	DecorationCreateTextEditorDecorationType      => "sky://decoration/createTextEditorDecorationType",

	DecorationDisposeTextEditorDecorationType     => "sky://decoration/disposeTextEditorDecorationType",
}

/// Proves the Sky event table round-trips, uses the `sky://` scheme, keeps
/// wires unique and agrees with the TypeScript mirror.
#[cfg(test)]
mod Test {
	/// The declaration as `(Variant, Wire)` pairs, in source order.
	fn Declared() -> Vec<(String, String)> {
		Enum::All()
			.iter()
			.map(|Variant| {
				(Variant.Name().to_string(), Variant.AsStr().to_string())
			})
			.collect()
	}

	/// Every wire string parses back to its own event.
	#[test]
	fn RoundTrip() {
		for Variant in Enum::All() {
			let Wire = Variant.AsStr();

			assert_eq!(
				*Variant,
				Enum::from_str(Wire).expect("round-trip"),
				"{} failed round-trip",
				Wire
			);
		}
	}

	/// Every event wire uses the `sky://` scheme.
	#[test]
	fn EveryWireStartsWithSkyScheme() {
		for Variant in Enum::All() {
			assert!(
				Variant.AsStr().starts_with("sky://"),
				"{} does not use the sky:// scheme",
				Variant.AsStr()
			);
		}
	}

	/// An unknown or empty wire string is refused.
	#[test]
	fn RejectsUnknown() {
		assert!(Enum::from_str("mountain://nope").is_err());

		assert!(Enum::from_str("").is_err());
	}

	/// Guards against drift between this Rust enum and its TS mirror at
	/// `Element/Wind/Source/IPC/SkyEvent.ts`. Both files are hand-edited, so
	/// the test reads the TS registry object and asserts the complete
	/// variant-to-wire pairing, not merely that the two wire sets have the
	/// same members: a swapped mapping has identical membership.
	///
	/// A standalone Common checkout has no Wind sibling. That is
	/// `NotEvaluated`, never agreement - the cross-language check did not run.
	#[test]
	fn RustAndTypeScriptTablesAgree() {
		/// The one property whose TypeScript spelling differs from the Rust
		/// variant while binding the same wire. Declared, never inferred.
		const Aliases:&[(&str, &str)] =
			&[("TerminalProcessID", "TerminalProcessId")];

		use std::path::PathBuf;

		use crate::IPC::TypeScriptRegistry::{CompareAliased, Outcome};

		match CompareAliased(
			&PathBuf::from(env!("CARGO_MANIFEST_DIR"))
				.join("../Wind/Source/IPC/SkyEvent.ts"),
			&Declared(),
			Aliases,
		) {
			Outcome::Agree => {},

			Outcome::NotEvaluated { Reason } => {
				println!("NotEvaluated: {Reason}");
			},

			Outcome::Drift(Drift) => {
				panic!(
					"SkyEvent drift between Rust and TS:\n  only in Rust: \
					 {:?}\n  only in TS:   {:?}\n  mismatched:   {:?}",
					Drift.OnlyInRust, Drift.OnlyInTypeScript, Drift.Mismatched
				);
			},
		}
	}

	/// The scraper must not turn a comment into an event. Covers `//` line
	/// comments, `/* ... */` block comments, and a doc comment that quotes a
	/// URI in backticks; only the live entry may survive.
	#[test]
	fn ScraperIgnoresCommentedOutEvents() {
		let Wires =
			ScrapeTypeScriptWires(include_str!("SkyEvent/Test/Commented.ts"));

		assert_eq!(
			Wires,
			vec!["sky://live/event".to_string()],
			"a comment contributed a phantom event: {:?}",
			Wires
		);

		use crate::IPC::TypeScriptRegistry::ScrapeTypeScriptWires;
	}

	/// The same probe against the real registry: splice all three comment
	/// forms into `SkyEvent.ts` itself and require the scraped set to still
	/// equal the Rust table in both directions. A commented URI that leaked
	/// through would land here as phantom drift instead of silently
	/// shifting the TS set.
	#[test]
	fn CommentedURIsInTheRealRegistryStayOut() {
		let TSPath = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/IPC/SkyEvent.ts");

		let Source = Compositional::Recover! {
			Result: std::fs::read_to_string(&TSPath),

			Miss: return,
		};

		let Probes = concat!(
			"\n	// GhostEvent: \"sky://ghost/line\",\n",
			"\n	/* GhostEvent: \"sky://ghost/block\", */\n",
			"\n	// Doc: `\"sky://ghost/doc\"` is quoted, not live.\n",
		);

		let Injected = Source.replacen(
			"export default {",
			&format!("export default {{{Probes}"),
			1,
		);

		let TSWires:HashSet<String> =
			ScrapeTypeScriptWires(&Injected).into_iter().collect();

		let RsWires:HashSet<String> =
			Enum::All().iter().map(|V| V.AsStr().to_string()).collect();

		let Phantom:Vec<_> = TSWires.difference(&RsWires).collect();

		assert!(
			Phantom.is_empty(),
			"a commented URI in SkyEvent.ts became a phantom event: {:?}",
			Phantom
		);

		use std::{collections::HashSet, path::PathBuf};

		use crate::IPC::TypeScriptRegistry::ScrapeTypeScriptWires;
	}

	/// No two events share a wire string.
	#[test]
	fn UniqueWireStrings() {
		let mut Seen = std::collections::HashSet::new();

		for Variant in Enum::All() {
			assert!(
				Seen.insert(Variant.AsStr()),
				"duplicate wire: {}",
				Variant.AsStr()
			);
		}
	}

	/// Every generated `Wire` constant equals its enum wire, and `Emit` hands
	/// that wire and the payload to the sink.
	#[test]
	fn WireConstantsAndEmitAgreeWithEnum() {
		for Variant in Enum::All() {
			assert_eq!(
				Variant.AsStr(),
				Variant.Wire(),
				"{} Wire constant drifted from AsStr",
				Variant.Name()
			);
		}

		let mut Seen:Option<(&'static str, u32)> = None;

		Enum::ThemeChange.Emit(7u32, |Wire, Payload| {
			Seen = Some((Wire, Payload));
		});

		assert_eq!(Seen, Some((Enum::ThemeChange.AsStr(), 7)));
	}

	/// Every concrete `sky://` wire a first-party Sky listener registers must
	/// be in the registry. Dynamic templates, generated files and test
	/// fixtures are skipped.
	///
	/// A standalone Common checkout has no Sky sibling: `NotEvaluated`, never
	/// agreement.
	#[test]
	fn EverySkyListenerWireIsInTheRegistry() {
		let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Sky/Source");

		if !Root.is_dir() {
			println!("NotEvaluated: the Sky source tree is absent");

			return;
		}

		let Known:std::collections::HashSet<String> = Enum::All()
			.iter()
			.map(|Variant| Variant.AsStr().to_string())
			.collect();

		let mut Stack:Vec<std::path::PathBuf> = vec![Root];

		let mut Missing:Vec<String> = Vec::new();

		C!(While_Some(Stack.pop(), Dir, {
			let Ok(Entries) = std::fs::read_dir(&Dir) else {
				continue;
			};

			for Entry in Entries.flatten() {
				let Path = Entry.path();

				if Path.is_dir() {
					if Path
						.file_name()
						.and_then(|Name| Name.to_str())
						.is_some_and(|Name| {
							matches!(
								Name,
								"Generated"
									| "Test"
									| "Tests"
									| "tests"
									| "node_modules"
									| "Target"
									| "target"
									| "dist"
							)
						}) {
						continue;
					}

					Stack.push(Path);

					continue;
				}

				if !matches!(
					Path.extension().and_then(|Each| Each.to_str()),
					Some("ts") | Some("tsx")
				) {
					continue;
				}

				if Path.file_stem().and_then(|Name| Name.to_str()).is_some_and(
					|Name| matches!(Name, "Test" | "Tests" | "tests"),
				) {
					continue;
				}

				let Ok(Text) = std::fs::read_to_string(&Path) else {
					continue;
				};

				for Part in Text.split('"') {
					if !Part.starts_with("sky://")
						|| Part.contains('{')
						|| Part.contains('$')
						|| Part.contains('\\')
					{
						continue;
					}

					if !Known.contains(Part) {
						Missing.push(Part.to_string());
					}
				}
			}
		}));

		Missing.sort();

		Missing.dedup();

		assert!(
			Missing.is_empty(),
			"Sky listener sky:// wires missing from SkyEvent.rs: {:?}",
			Missing
		);
	}

	/// Every concrete `sky://` wire Mountain or Vine emits must be in the
	/// registry; dynamic templates containing `{}` are skipped. A standalone
	/// Common checkout has no siblings: `NotEvaluated`, never agreement.
	///
	/// Test-only files and directories (`Test`, `Tests`, `tests`) are skipped:
	/// their fixture wires (`sky://test/...`, wildcard filters) are never
	/// emitted by a production bridge.
	#[test]
	fn EveryMountainEmitWireIsInTheRegistry() {
		let Roots = [
			std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
				.join("../Mountain/Configuration/Source"),
			std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
				.join("../Vine/Configuration/Source"),
		];

		let mut Stack:Vec<std::path::PathBuf> =
			Roots.iter().filter(|Root| Root.is_dir()).cloned().collect();

		if Stack.is_empty() {
			println!(
				"NotEvaluated: neither Mountain nor Vine source is present"
			);

			return;
		}

		let Known:std::collections::HashSet<String> = Enum::All()
			.iter()
			.map(|Variant| Variant.AsStr().to_string())
			.collect();

		let mut Missing:Vec<String> = Vec::new();

		C!(While_Some(Stack.pop(), Dir, {
			let Ok(Entries) = std::fs::read_dir(&Dir) else {
				continue;
			};

			for Entry in Entries.flatten() {
				let Path = Entry.path();

				if Path.is_dir() {
					if Path.file_name().and_then(|Name| Name.to_str())
						== Some("Generated")
					{
						continue;
					}

					// Test fixtures name synthetic wires (`sky://test/...`,
					// wildcard patterns) that no emitter ever sends.
					if Path
						.file_name()
						.and_then(|Name| Name.to_str())
						.is_some_and(|Name| {
							matches!(Name, "Test" | "Tests" | "tests")
						}) {
						continue;
					}

					Stack.push(Path);

					continue;
				}

				if Path.extension().and_then(|Each| Each.to_str()) != Some("rs")
				{
					continue;
				}

				// Test-only files carry fixture wires, not emitted wires.
				if Path.file_stem().and_then(|Name| Name.to_str()).is_some_and(
					|Name| matches!(Name, "Test" | "Tests" | "tests"),
				) {
					continue;
				}

				let Ok(Text) = std::fs::read_to_string(&Path) else {
					continue;
				};

				// Legacy unreachable handlers keep reference wire strings that
				// were removed from the live table; they are not emitters.
				if Text
					.lines()
					.take(32)
					.any(|Each| Each.trim() == "//! ## Legacy")
				{
					continue;
				}

				for Part in Text.split('"') {
					if !Part.starts_with("sky://") || Part.contains('{') {
						continue;
					}

					if !Known.contains(Part) {
						Missing.push(Part.to_string());
					}
				}
			}
		}));

		Missing.sort();

		Missing.dedup();

		assert!(
			Missing.is_empty(),
			"Mountain/Vine emit sky:// wires missing from SkyEvent.rs: {:?}",
			Missing
		);
	}

	use std::str::FromStr;

	use super::Enum;
}
