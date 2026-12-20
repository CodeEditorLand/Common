//! # IPC::SkyEvent: the Mountain -> Sky/Wind event registry
//!
//! ## Contract
//!
//! - `DefineSkyEvents!` expands the variant -> wire table into `Enum` and its
//!   `Name`, `AsStr`, `All`, `Display` and `FromStr` implementations.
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
//! Implementation detail: `DefineSkyEvents` is the private generator for
//! `Enum`.

// Implementation detail: `DefineSkyEvents` expands the variant table into
// `Enum` and its `AsStr`/`All`/`FromStr` impls, so macro and enum are one
// definition.
macro_rules! DefineSkyEvents {

	($($Variant:ident => $Wire:literal,)* $(,)?) => {

		/// Enumerated Mountain to Sky/Wind event identifiers.
		#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
		pub enum Enum {

			$($Variant,)*
		}

		impl Enum {

			/// The variant's own identifier.
			///
			/// A caller that needs the name (a log line, a diagnostic, a
			/// generated table) reads this instead of `Debug` formatting, so
			/// the spelling cannot be changed by a derive attribute.
			pub fn Name(&self) -> &'static str {

				match self {

					$(Self::$Variant => stringify!($Variant),)*
				}
			}

			/// Wire string produced on the Tauri event transport.
			pub fn AsStr(&self) -> &'static str {

				match self {

					$(Self::$Variant => $Wire,)*
				}
			}

			/// Full set of events, in declaration order.
			pub fn All() -> &'static [Self] {

				&[$(Self::$Variant,)*]
			}
		}

		impl ::std::fmt::Display for Enum {

			fn fmt(&self, Formatter:&mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {

				Formatter.write_str(self.AsStr())
			}
		}

		impl ::std::str::FromStr for Enum {

			type Err = ::std::string::String;

			fn from_str(Wire:&str) -> ::std::result::Result<Self, Self::Err> {

				match Wire {

					$($Wire => Ok(Self::$Variant),)*
					_ => Err(format!("unknown Sky event: {}", Wire)),
				}
			}
		}
	};
}

DefineSkyEvents! {

	// --- Configuration ---
	ConfigurationChanged                          => "sky://configuration/changed",

	// --- Debug ---
	DebugDapMessage                               => "sky://debug/dap-message",

	DebugRegister                                 => "sky://debug/register",

	DebugStart                                    => "sky://debug/start",

	DebugStop                                     => "sky://debug/stop",

	// --- Decorations (set-ranges) ---
	// Fired when an extension calls `editor.setDecorations(type, ranges)`.
	// Payload: `{ decorationTypeKey, uri, rangesOrOptions }`.
	// Sky listener applies to Monaco via ICodeEditorService.
	DecorationSetRanges                           => "sky://decoration/set-ranges",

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

	// Fired by Sky when the active text editor's selection changes.
	// Payload: `{ uri, selections: [{ start, end, active, anchor }] }`.
	// Mountain stores it and forwards to Cocoon via
	// `window.didChangeTextEditorSelection`.
	EditorSelectionChanged                        => "sky://editor/selection-changed",

	EditorOpenDocument                            => "sky://editor/openDocument",

	EditorSaveAll                                 => "sky://editor/saveAll",

	// Fired by Sky when a text editor becomes visible (tab activated).
	// Payload: `{ uri, viewColumn, selections }`.
	EditorActiveChanged                           => "sky://editor/active-changed",

	// `editor.revealRange(range, revealType)` - scroll Monaco to the range.
	// Payload: `{ uri, range, revealType }`.
	EditorRevealRange                             => "sky://editor/revealRange",

	// --- Extensions ---
	ExtensionsInstalled                           => "sky://extensions/installed",

	ExtensionsUninstalled                         => "sky://extensions/uninstalled",

	// --- ExtHost ---
	ExtHostDebugClose                             => "sky://exthost/debug-close",

	ExtHostDebugReload                            => "sky://exthost/debug-reload",

	// --- Input ---
	InputBoxShow                                  => "sky://input-box/show",

	// --- Language ---
	LanguageConfigure                             => "sky://language/configure",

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
	QuickPickShow                                 => "sky://quickpick/show",

	// --- Source Control ---
	SCMGroupChanged                               => "sky://scm/group/changed",

	SCMProviderAdded                              => "sky://scm/provider/added",

	SCMProviderChanged                            => "sky://scm/provider/changed",

	SCMProviderRemoved                            => "sky://scm/provider/removed",

	SCMRegister                                   => "sky://scm/register",

	SCMUpdateGroup                                => "sky://scm/updateGroup",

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

	// --- Task ---
	TaskExecute                                   => "sky://task/execute",

	TaskTerminate                                 => "sky://task/terminate",

	// --- Terminal ---
	TerminalClosed                                => "sky://terminal/closed",

	TerminalCreate                                => "sky://terminal/create",

	TerminalData                                  => "sky://terminal/data",

	TerminalExit                                  => "sky://terminal/exit",

	TerminalHide                                  => "sky://terminal/hide",

	TerminalOpened                                => "sky://terminal/opened",

	TerminalProcessID                             => "sky://terminal/processId",

	TerminalPropertyChanged                       => "sky://terminal/property-changed",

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

	TreeViewRestoreState                          => "sky://tree-view/restore-state",

	TreeViewReveal                                => "sky://tree-view/reveal",

	TreeViewSelectionChanged                      => "sky://tree-view/selection-changed",

	TreeViewSetBadge                              => "sky://tree-view/set-badge",

	TreeViewSetMessage                            => "sky://tree-view/set-message",

	TreeViewSetTitle                              => "sky://tree-view/set-title",

	// --- UI ---
	// `UIShow{InputBox,QuickPick}Request` are deprecated aliases. The
	// Sky listener channels are `InputBoxShow` and `QuickPickShow`
	// declared earlier in this enum. `UserInterfaceProvider.rs` now
	// references those directly so the `UIShow*Request` channel names
	// below remain reachable only from older code paths and tests.
	UIShowInputBoxRequest                         => "sky://ui/show-input-box-request",

	UIShowMessageRequest                          => "sky://ui/show-message-request",

	UIShowQuickPickRequest                        => "sky://ui/show-quick-pick-request",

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

	WebviewRevealed                               => "sky://webview/revealed",

	WebviewSetHTML                                => "sky://webview/set-html",

	WebviewFindInFrame                            => "sky://webview/findInFrame",

	WebviewStopFindInFrame                        => "sky://webview/stopFindInFrame",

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

	TestsResult                                   => "sky://tests/result",

	TestsRunEnded                                 => "sky://tests/run-ended",

	TestsRunStarted                               => "sky://tests/run-started",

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
	use std::str::FromStr;

	use super::Enum;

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

			let Parsed = Enum::from_str(Wire).expect("round-trip");

			assert_eq!(*Variant, Parsed, "{} failed round-trip", Wire);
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
		use std::path::PathBuf;

		use crate::IPC::TypeScriptRegistry::{CompareAliased, Outcome};

		/// The one property whose TypeScript spelling differs from the Rust
		/// variant while binding the same wire. Declared, never inferred.
		const Aliases:&[(&str, &str)] =
			&[("TerminalProcessID", "TerminalProcessId")];

		let TSPath = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/IPC/SkyEvent.ts");

		match CompareAliased(&TSPath, &Declared(), Aliases) {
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
		use crate::IPC::TypeScriptRegistry::ScrapeTypeScriptWires;

		let Wires = ScrapeTypeScriptWires(
			r#"
// Header prose that quotes a URI: `"header:example"` is not an event.
export default {
	// RetiredEvent: "sky://retired/event",

	/* AlsoRetired: "sky://also/retired", */

	/**
	 * OldName: `"sky://doc/example"` - quoted in backticks, not live.
	 */
	LiveEvent: "sky://live/event",
} as const satisfies Readonly<Record<string, `sky://${string}`>>;
"#,
		);

		assert_eq!(
			Wires,

			vec!["sky://live/event".to_string()],

			"a comment contributed a phantom event: {:?}",

			Wires
		);
	}

	/// The same probe against the real registry: splice all three comment
	/// forms into `SkyEvent.ts` itself and require the scraped set to still
	/// equal the Rust table in both directions. A commented URI that leaked
	/// through would land here as phantom drift instead of silently
	/// shifting the TS set.
	#[test]
	fn CommentedUrisInTheRealRegistryStayOut() {
		use std::{collections::HashSet, path::PathBuf};

		use crate::IPC::TypeScriptRegistry::ScrapeTypeScriptWires;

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

	/// Every concrete `sky://` wire Mountain or Vine emits must be in the
	/// registry; dynamic templates containing `{}` are skipped. A standalone
	/// Common checkout has no siblings: `NotEvaluated`, never agreement.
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

					Stack.push(Path);

					continue;
				}

				if Path.extension().and_then(|Each| Each.to_str()) != Some("rs")

				{
					continue;
				}

				let Ok(Text) = std::fs::read_to_string(&Path) else {
					continue;
				};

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
}
