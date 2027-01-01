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
//! - Does not validate the TypeScript mirror at run time: `SkyEvent.ts` is
//!   generated from this table by Maintain Codegen Sync and freshness-checked
//!   by the build; there is no hand-maintained mirror or source-text test.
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

		/// One canonical `Notice<ChannelSubject>` Container row per authored Sky event wire.
		pub fn Rows() -> Vec<crate::Notice::ChannelNotice> {
			Enum::All()
				.iter()
				.map(|Variant| {
					let Wire = Variant.Wire();

					let Channel = crate::Notice::Channel {
						ChannelKind:crate::Notice::ChannelKind::Enum::SkyEvent,
						ChannelID:Wire.to_string(),
						Route:Wire.to_string(),
						Table:String::from("SkyEvent"),
						Dispatch:String::from("SkyEvent"),
						Policy:String::from("Wind"),
						Filter:String::new(),
						Subscriber:String::new(),
						Direction:String::from("HostToClient"),
						Scope:String::from("Sky"),
						Correlation:String::new(),
						Sequence:0,
						Retention:String::new(),
						Backpressure:String::from("Bounded"),
						Ack:String::from("None"),
						Reply:String::from("None"),
						Wire:Wire.to_string(),
						Codec:String::from("JSON"),
						Event:Wire.to_string(),
						Message:Wire.to_string(),
						Priority:String::from("Normal"),
						Ordering:String::new(),
						Compression:String::new(),
						Transport_Hint:String::from("TauriEvents"),
					};

					super::Channel::Row(Wire.to_string(), Channel)
				})
				.collect()
		}
	};
}

DefineSkyEvents! {

	// Provenance note: `SkyChannels.ts` `EmittedFrom` is a syntactic scan of
	// every `.emit("sky://...")` site plus resolved helper callers. The legacy,
	// unreachable typed gRPC handlers under
	// `Element/Mountain/Configuration/Source/RPC/CocoonService/` (`Auth`,
	// `Debug`, `FileSystem`, `Output`, `Task`, `Terminal`, `TreeView`,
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
	// Fired by `Environment/Core/NotebookProvider.rs` (`OpenNotebookDocument`)
	// and `MainThreadNotebooks::Document::HydrateNotebookFromEnvironment::Fn`
	// after a Mountain-origin notebook document is created/opened (including a
	// serializer-hydrated document). Stock `MainThreadNotebookDocuments` owns
	// the ext-host open flow. Payload: `{ uri, viewType, cells?, metadata? }`.
	NotebookOpened                               => "sky://notebook/opened",

	// Fired by `MainThreadNotebooks::Kernel::CloseNotebook::Fn` (the
	// `sky:notebook:closed` IPC arm) after the document, its editors and its
	// executions are evicted. Payload: `{ uri }`.
	NotebookClosed                               => "sky://notebook/closed",

	// Fired per cell after the status-bar providers are pulled for an opened
	// Mountain-origin notebook (`MainThreadNotebooks::Document::ProvideCellStatusBar`).
	// Stock `MainThreadNotebooks` owns the ext-host status-bar flow. Payload:
	// `{ cacheId, index, items, uri }`.
	NotebookCellStatusBar                        => "sky://notebook/cell-status-bar",

	// The former editor-properties-changed, document-changed and
	// kernel-registered/updated/removed/affinity channels were emitted only by
	// MainThread notebook arms that the stock-renderer ownership gate refuses
	// (all `MainThreadNotebook*` rows are StockRenderer, MountainForward=false);
	// stock `MainThreadNotebookDocuments`/`MainThreadNotebookEditors`/
	// `MainThreadNotebookKernels` own those ext-host flows and the dead
	// variants were removed.
	DebugBreakpointsChanged                       => "sky://debug/breakpointsChanged",

	DebugSessionEnd                               => "sky://debug/sessionEnd",

	DebugSessionStart                             => "sky://debug/sessionStart",

	DebugStopped                                  => "sky://debug/stopped",

	DiagnosticGetBootMarks                        => "sky://diagnostic/get-boot-marks",

	EditorDiff                                    => "sky://editor/diff",

	LanguageServerStatus                          => "sky://language/server-status",

	SearchProgress                                => "sky://search/progress",

	StorageChanged                                => "sky://storage/changed",

	TaskCompleted                                 => "sky://task/completed",

	TestEmitFailureDiagnostics                    => "sky://test/emit-failure-diagnostics",

	TestEmitSuccessDiagnostics                    => "sky://test/emit-success-diagnostics",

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

	SecurityIncident                              => "sky://security/incident",

	// --- Dynamic suffixes Vine emits via DebugLifecycle/DecorationTypeLifecycle ---
	DebugAddBreakpoints                           => "sky://debug/addBreakpoints",

	DebugRemoveBreakpoints                        => "sky://debug/removeBreakpoints",

	DebugConsoleAppend                            => "sky://debug/consoleAppend",

	DecorationCreateTextEditorDecorationType      => "sky://decoration/createTextEditorDecorationType",

	DecorationDisposeTextEditorDecorationType     => "sky://decoration/disposeTextEditorDecorationType",
}

/// The generated DOM mirror event name for each Sky wire that fans out to a
/// `cel:*` CustomEvent; every other wire has no DOM mirror. This is the one
/// authored source consumed by `DeriveSkyChannel::SkyChannel::Rows` and emitted
/// as the generated `SkyChannels` `DomMirror` column.
pub const DomMirrors:&[(&str, &str)] = &[
	("sky://commands/executed", "cel:commands:executed"),

	("sky://debug/breakpointsChanged", "cel:debug:breakpoints-changed"),

	("sky://debug/stopped", "cel:debug:stopped"),

	("sky://editor/active-changed", "cel:editor:active-changed"),

	("sky://language/server-status", "cel:language:server-status"),

	("sky://storage/changed", "cel:storage:changed"),

	("sky://task/completed", "cel:task:completed"),

	("sky://test/payload", "cel:test:payload"),

	("sky://webview/configuration-update", "cel:webview:configuration-update"),

	("sky://webview/keybindings-update", "cel:webview:keybindings-update"),

	("sky://webview/ready", "cel:webview:ready"),

	("sky://webview/theme-update", "cel:webview:theme-update"),

	("sky://workspace/enter", "cel:workspace:enter"),

	("sky://debug/stop", "cel:debug:stop"),

	("sky://documents/renamed", "cel:documents:renamed"),

	("sky://vfs/fileChange", "cel:vfs:fileChange"),

	("sky://webview/created", "cel:webview:created"),

	("sky://webview/disposed", "cel:webview:disposed"),

	("sky://webview/findInFrame", "cel:webview:findInFrame"),

	("sky://webview/options-changed", "cel:webview:options-changed"),

	("sky://webview/revealed", "cel:webview:revealed"),

	("sky://webview/stopFindInFrame", "cel:webview:stopFindInFrame"),
];

/// Proves the Sky event table round-trips, uses the `sky://` scheme, keeps
/// wires unique and emits its generated wire constant.
#[cfg(test)]
mod Test {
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

	/// No two events share a wire string.
	#[test]
	fn UniqueWireStrings() {
		let mut Seen = BBTreeSet::new();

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

	use std::str::FromStr;

	use bbtree::unsync::BBTreeSet;

	use super::Enum;
}
