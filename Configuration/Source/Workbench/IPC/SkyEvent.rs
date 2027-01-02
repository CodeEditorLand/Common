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
	// Generated from Common::IPC::Descriptor::Table by Maintain Codegen Sync; do not edit rows by hand.
	ConfigurationChanged => "sky://configuration/changed",
	DebugDAPMessage => "sky://debug/dap-message",
	DebugRegister => "sky://debug/register",
	DebugStart => "sky://debug/start",
	DebugStop => "sky://debug/stop",
	DecorationSetRanges => "sky://decoration/set-ranges",
	DecorationsChanged => "sky://decorations/changed",
	DiagnosticsChanged => "sky://diagnostics/changed",
	CustomEditorSaved => "sky://customEditor/saved",
	DialogOpen => "sky://dialog/open",
	DialogSave => "sky://dialog/save",
	DocumentsOpen => "sky://documents/open",
	DocumentsRenamed => "sky://documents/renamed",
	DocumentsSaved => "sky://documents/saved",
	EditorApplyEdits => "sky://editor/applyEdits",
	EditorApplyTextEdits => "sky://editor/apply-text-edits",
	EditorOpenDocument => "sky://editor/openDocument",
	EditorSaveAll => "sky://editor/saveAll",
	EditorTabClose => "sky://editor/tab-close",
	EditorTabGroupClose => "sky://editor/tab-group-close",
	EditorActiveChanged => "sky://editor/active-changed",
	EditorRevealRange => "sky://editor/revealRange",
	EditorInsetCreated => "sky://editor/inset-created",
	EditorInsetDisposed => "sky://editor/inset-disposed",
	EditorInsetMessage => "sky://editor/inset-message",
	EditorInsetSetHTML => "sky://editor/inset-set-html",
	EditorInsetSetOptions => "sky://editor/inset-set-options",
	ExtensionsInstalled => "sky://extensions/installed",
	ExtensionsUninstalled => "sky://extensions/uninstalled",
	ExtHostDebugClose => "sky://exthost/debug-close",
	ExtHostDebugReload => "sky://exthost/debug-reload",
	InputBoxHide => "sky://input-box/hide",
	InputBoxShow => "sky://input-box/show",
	LanguageComputeFullSyntaxHighlighting => "sky://language/computeFullSyntaxHighlighting",
	LanguageConfigure => "sky://language/configure",
	LanguageTokensAtPosition => "sky://language/tokensAtPosition",
	LanguagesSetDocumentLanguage => "sky://languages/setDocumentLanguage",
	LifecyclePhaseChanged => "sky://lifecycle/phaseChanged",
	LifecycleWillShutdown => "sky://lifecycle/willShutdown",
	NativeOpenExternal => "sky://native/openExternal",
	NotificationProgressBegin => "sky://notification/progress-begin",
	NotificationProgressEnd => "sky://notification/progress-end",
	NotificationProgressUpdate => "sky://notification/progress-update",
	NotificationShow => "sky://notification/show",
	OutputAppend => "sky://output/append",
	OutputClear => "sky://output/clear",
	OutputCreate => "sky://output/create",
	OutputDispose => "sky://output/dispose",
	OutputHide => "sky://output/hide",
	OutputReplace => "sky://output/replace",
	OutputReveal => "sky://output/reveal",
	OutputShow => "sky://output/show",
	ProgressBegin => "sky://progress/begin",
	ProgressComplete => "sky://progress/complete",
	ProgressEnd => "sky://progress/end",
	ProgressReport => "sky://progress/report",
	ProgressStart => "sky://progress/start",
	ProgressUpdate => "sky://progress/update",
	QuickPickHide => "sky://quickpick/hide",
	QuickPickShow => "sky://quickpick/show",
	StatusBarCreate => "sky://statusbar/create",
	StatusBarDispose => "sky://statusbar/dispose",
	StatusBarDisposeEntry => "sky://statusbar/dispose-entry",
	StatusBarDisposeMessage => "sky://statusbar/dispose-message",
	StatusBarSetEntry => "sky://statusbar/set-entry",
	StatusBarSetMessage => "sky://statusbar/set-message",
	StatusBarUpdate => "sky://statusbar/update",
	TerminalCreate => "sky://terminal/create",
	TerminalData => "sky://terminal/data",
	TerminalExit => "sky://terminal/exit",
	TerminalHide => "sky://terminal/hide",
	TerminalProcessID => "sky://terminal/processId",
	TerminalPropertyChanged => "sky://terminal/property-changed",
	TerminalReplay => "sky://terminal/replay",
	TerminalResize => "sky://terminal/resize",
	TerminalShow => "sky://terminal/show",
	TestRegistered => "sky://test/registered",
	TestRunStarted => "sky://test/run-started",
	TestRunStatusChanged => "sky://test/run-status-changed",
	ThemeChange => "sky://theme/change",
	TreeViewCreate => "sky://tree-view/create",
	TreeViewDispose => "sky://tree-view/dispose",
	TreeViewNodeExpanded => "sky://tree-view/node-expanded",
	TreeViewRefresh => "sky://tree-view/refresh",
	TreeViewResolveDropFileData => "sky://tree-view/resolveDropFileData",
	TreeViewRestoreState => "sky://tree-view/restore-state",
	TreeViewReveal => "sky://tree-view/reveal",
	TreeViewSelectionChanged => "sky://tree-view/selection-changed",
	TreeViewSetBadge => "sky://tree-view/set-badge",
	TreeViewSetMessage => "sky://tree-view/set-message",
	TreeViewSetTitle => "sky://tree-view/set-title",
	UIShowMessageRequest => "sky://ui/show-message-request",
	VFSFileChange => "sky://vfs/fileChange",
	WebviewCreate => "sky://webview/create",
	WebviewCreated => "sky://webview/created",
	WebviewDispose => "sky://webview/dispose",
	WebviewDisposed => "sky://webview/disposed",
	WebviewMessage => "sky://webview/message",
	WebviewOptionsChanged => "sky://webview/options-changed",
	WebviewPostMessage => "sky://webview/post-message",
	WebviewRegisterSerializer => "sky://webview/registerSerializer",
	WebviewRevealed => "sky://webview/revealed",
	WebviewSetHTML => "sky://webview/set-html",
	WebviewFindInFrame => "sky://webview/findInFrame",
	WebviewStopFindInFrame => "sky://webview/stopFindInFrame",
	WebviewUnregisterSerializer => "sky://webview/unregisterSerializer",
	WindowShowTextDocument => "sky://window/showTextDocument",
	WorkSpaceApplyEdit => "sky://workspace/applyEdit",
	WorkSpacesChanged => "sky://workspaces/changed",
	CommandExecute => "sky://command/execute",
	CommandRegister => "sky://command/register",
	CommandsExecuted => "sky://commands/executed",
	AISettingsSearchProviderRegistered => "sky://aiSettingsSearch/providerRegistered",
	AISettingsSearchProviderUnregistered => "sky://aiSettingsSearch/providerUnregistered",
	AISettingsSearchResult => "sky://aiSettingsSearch/result",
	AISettingsSearchStarted => "sky://aiSettingsSearch/started",
	CommentsThreadsChanged => "sky://comments/threads-changed",
	NotebookOpened => "sky://notebook/opened",
	NotebookClosed => "sky://notebook/closed",
	NotebookCellStatusBar => "sky://notebook/cell-status-bar",
	DebugBreakpointsChanged => "sky://debug/breakpointsChanged",
	DebugSessionEnd => "sky://debug/sessionEnd",
	DebugSessionStart => "sky://debug/sessionStart",
	DebugStopped => "sky://debug/stopped",
	DiagnosticGetBootMarks => "sky://diagnostic/get-boot-marks",
	EditorDiff => "sky://editor/diff",
	LanguageServerStatus => "sky://language/server-status",
	SearchProgress => "sky://search/progress",
	StorageChanged => "sky://storage/changed",
	TaskCompleted => "sky://task/completed",
	TestEmitFailureDiagnostics => "sky://test/emit-failure-diagnostics",
	TestEmitSuccessDiagnostics => "sky://test/emit-success-diagnostics",
	TestPayload => "sky://test/payload",
	TestsControllerCreated => "sky://tests/controller-created",
	TestsCoverage => "sky://tests/coverage",
	TestsDiff => "sky://tests/diff",
	TestsProfile => "sky://tests/profile",
	TestsProfileRemoved => "sky://tests/profile-removed",
	TestsProfileUpdated => "sky://tests/profile-updated",
	TestsResult => "sky://tests/result",
	TestsRunEnded => "sky://tests/run-ended",
	TestsRunStarted => "sky://tests/run-started",
	TestsRunUpdated => "sky://tests/run-updated",
	TestsTaskFinished => "sky://tests/task-finished",
	TestsTaskStarted => "sky://tests/task-started",
	WebviewConfigurationUpdate => "sky://webview/configuration-update",
	WebviewKeybindingsUpdate => "sky://webview/keybindings-update",
	WebviewReady => "sky://webview/ready",
	WebviewThemeUpdate => "sky://webview/theme-update",
	WindowCloseRequested => "sky://window/close-requested",
	WindowMaximizeChanged => "sky://window/maximize-changed",
	WorkspaceEnter => "sky://workspace/enter",
	WorkspaceSave => "sky://workspace/save",
	WorkspaceSaveAll => "sky://workspace/saveAll",
	WorkspaceSaveAs => "sky://workspace/saveAs",
	WorkspaceTrustChanged => "sky://workspace/trustChanged",
	WebviewSetTitle => "sky://webview/setTitle",
	WebviewSetIconPath => "sky://webview/setIconPath",
	WebviewUpdateView => "sky://webview/updateView",
	WebviewSetOptions => "sky://webview/setOptions",
	WebviewRegisterView => "sky://webview/registerView",
	WebviewUnregisterView => "sky://webview/unregisterView",
	WebviewReveal => "sky://webview/reveal",
	WebviewRegisterCustomEditor => "sky://webview/registerCustomEditor",
	WebviewUnregisterCustomEditor => "sky://webview/unregisterCustomEditor",
	CommandUnregister => "sky://command/unregister",
	SecurityIncident => "sky://security/incident",
	DebugAddBreakpoints => "sky://debug/addBreakpoints",
	DebugRemoveBreakpoints => "sky://debug/removeBreakpoints",
	DebugConsoleAppend => "sky://debug/consoleAppend",
	DecorationCreateTextEditorDecorationType => "sky://decoration/createTextEditorDecorationType",
	DecorationDisposeTextEditorDecorationType => "sky://decoration/disposeTextEditorDecorationType",
}

/// The generated DOM mirror event name for each Sky wire that fans out to a
/// `cel:*` CustomEvent; every other wire has no DOM mirror. This is the one
/// authored source consumed by `DeriveSkyChannel::SkyChannel::Rows` and emitted
/// as the generated `SkyChannels` `DomMirror` column.
pub const DomMirrors: &[(&str, &str)] = &[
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

		let mut Seen: Option<(&'static str, u32)> = None;

		Enum::ThemeChange.Emit(7u32, |Wire, Payload| {
			Seen = Some((Wire, Payload));
		});

		assert_eq!(Seen, Some((Enum::ThemeChange.AsStr(), 7)));
	}

	use std::str::FromStr;

	use bbtree::unsync::BBTreeSet;

	use super::Enum;
}
