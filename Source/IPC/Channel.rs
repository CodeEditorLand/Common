//! # Channel Registry - single source of truth for Wind ↔ Mountain IPC
//!
//! Every Tauri `invoke` request from Wind is a string-typed RPC. Historically
//! that string was hand-kept on both sides (Rust `match command.as_str()` in
//! `Mountain/Source/IPC/WindServiceHandlers.rs` and string literals in Wind's
//! `Effect/*/Live.ts` files). The result: drift - a channel could be declared
//! in Wind, referenced in Mountain's match, and still have no implementation
//! (the `extensions:install` no-op stub shipped for months).
//!
//! `Channel` is the enumerated registry. Rust callers dispatch on the variant;
//! the wire string is produced by `AsStr()` and parsed by `FromStr`. The
//! matching TypeScript const object lives at
//! `Element/Wind/Source/IPC/Channel.ts` - hand-kept, and guarded against drift
//! by the `RustAndTypeScriptTablesAgree` test below (a full codegen would be
//! overkill for a table this size).
//!
//! ## Why a declarative macro?
//!
//! The variant → wire-string mapping is pure data. `DefineChannels!` expands
//! it into the enum body, `AsStr`, `All`, and `FromStr` in one pass so adding
//! a channel is a single-line change that compilers can't forget.
//!
//! ## Channel priority classes (Atom O3)
//!
//! `Priority` returns the Echo scheduler lane a given channel should dispatch
//! on. Used by the O1 wrap in `mountain_ipc_invoke` so user-facing latency
//! never queues behind background work. Three classes:
//!
//!   - `High`: direct user action (commands, file read, terminal input,
//!     notifications, VSIX install).
//!   - `Low`: background / deferrable (search, logging, update checks,
//!     offline-gallery stubs).
//!   - `Normal`: everything else.
//!
//! Implementation detail: `DefineChannels` is the private generator for `Enum`.
//!
//! Exports: `Enum`.

// Implementation detail: `DefineChannels` generates `Enum` and its
// `AsStr`/`All`/`Display`/`FromStr` impls from the variant table below, so the
// macro and the enum it emits are one definition.
macro_rules! DefineChannels {

	($($Variant:ident => $Wire:literal,)* $(,)?) => {

		/// Enumerated IPC channel identifiers for Wind ↔ Mountain calls.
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

			/// Wire string produced on the Tauri transport.
			pub fn AsStr(&self) -> &'static str {

				match self {

					$(Self::$Variant => $Wire,)*
				}
			}

			/// Full set of channels, in declaration order.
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
					_ => Err(format!("unknown IPC channel: {}", Wire)),
				}
			}
		}
	};
}

DefineChannels! {

	// --- Cocoon bridge ---
	CocoonExtensionHostMessage                    => "cocoon:extensionHostMessage",

	// --- Commands ---
	CommandsExecute                               => "commands:execute",

	CommandsGetAll                                => "commands:getAll",

	// --- Configuration ---
	ConfigurationGet                              => "configuration:get",

	ConfigurationInspect                          => "configuration:inspect",

	ConfigurationLookup                           => "configuration:lookup",

	ConfigurationUpdate                           => "configuration:update",

	// --- Decorations ---
	DecorationsClear                              => "decorations:clear",

	DecorationsGet                                => "decorations:get",

	DecorationsGetMany                            => "decorations:getMany",

	DecorationsSet                                => "decorations:set",

	// --- Diagnostics ---
	DiagnosticLog                                 => "diagnostic:log",

	// --- Encryption ---
	EncryptionDecrypt                             => "encryption:decrypt",

	EncryptionEncrypt                             => "encryption:encrypt",

	// --- Environment ---
	EnvironmentGet                                => "environment:get",

	// --- Extension host debug service ---
	ExtensionHostDebugServiceAttachSession        => "extensionhostdebugservice:attachSession",

	ExtensionHostDebugServiceClose                => "extensionhostdebugservice:close",

	ExtensionHostDebugServiceReload               => "extensionhostdebugservice:reload",

	ExtensionHostDebugServiceTerminateSession     => "extensionhostdebugservice:terminateSession",

	// --- Extensions ---
	ExtensionsActivate                            => "extensions:activate",

	ExtensionsDownload                            => "extensions:download",

	ExtensionsGet                                 => "extensions:get",

	ExtensionsGetAll                              => "extensions:getAll",

	ExtensionsGetExtensions                       => "extensions:getExtensions",

	ExtensionsGetExtensionsControlManifest        => "extensions:getExtensionsControlManifest",

	ExtensionsGetInstalled                        => "extensions:getInstalled",

	ExtensionsGetCoreTranslation                  => "extensions:getCoreTranslation",

	ExtensionsGetRecommendations                  => "extensions:getRecommendations",

	ExtensionsGetUninstalled                      => "extensions:getUninstalled",

	ExtensionsGetManifest                         => "extensions:getManifest",

	ExtensionsInstall                             => "extensions:install",

	ExtensionsSearch                              => "extensions:search",

	ExtensionsIsActive                            => "extensions:isActive",

	ExtensionsQuery                               => "extensions:query",

	ExtensionsReinstall                           => "extensions:reinstall",

	ExtensionsResetPinnedState                    => "extensions:resetPinnedStateForAllUserExtensions",

	ExtensionsScanSystemExtensions                => "extensions:scanSystemExtensions",

	ExtensionsScanUserExtensions                  => "extensions:scanUserExtensions",

	ExtensionsUninstall                           => "extensions:uninstall",

	ExtensionsUpdateMetadata                      => "extensions:updateMetadata",

	// --- File system ---
	FileCloneFile                                 => "file:cloneFile",

	FileClose                                     => "file:close",

	FileCopy                                      => "file:copy",

	FileDelete                                    => "file:delete",

	FileExists                                    => "file:exists",

	FileMkdir                                     => "file:mkdir",

	FileMove                                      => "file:move",

	FileOpen                                      => "file:open",

	FileRead                                      => "file:read",

	FileReadBinary                                => "file:readBinary",

	FileReaddir                                   => "file:readdir",

	FileReadFile                                  => "file:readFile",

	FileRealpath                                  => "file:realpath",

	FileRename                                    => "file:rename",

	FileStat                                      => "file:stat",

	FileUnwatch                                   => "file:unwatch",

	FileWatch                                     => "file:watch",

	FileWrite                                     => "file:write",

	FileWriteBinary                               => "file:writeBinary",

	FileWriteFile                                 => "file:writeFile",

	// --- Git (renderer `localGit` channel; stock VS Code names it
	//          `ILocalGitService`, shared-process wire "localGit"). Land
	//          routes each method to a Mountain subprocess handler that
	//          spawns native `git`.
	GitCancel                                     => "git:cancel",

	GitCheckout                                   => "git:checkout",

	GitClone                                      => "git:clone",

	GitExec                                       => "git:exec",

	GitFetch                                      => "git:fetch",

	GitIsAvailable                                => "git:isAvailable",

	GitPull                                       => "git:pull",

	GitRevListCount                               => "git:revListCount",

	GitRevParse                                   => "git:revParse",

	// --- History ---
	HistoryCanGoBack                              => "history:canGoBack",

	HistoryCanGoForward                           => "history:canGoForward",

	HistoryClear                                  => "history:clear",

	HistoryGetStack                               => "history:getStack",

	HistoryGoBack                                 => "history:goBack",

	HistoryGoForward                              => "history:goForward",

	HistoryPush                                   => "history:push",

	// --- Keybindings ---
	KeybindingAdd                                 => "keybinding:add",

	KeybindingEvaluateWhen                        => "keybinding:evaluateWhen",

	KeybindingGetAll                              => "keybinding:getAll",

	KeybindingLookup                              => "keybinding:lookup",

	KeybindingRemove                              => "keybinding:remove",

	KeybindingResolve                             => "keybinding:resolve",

	// --- Labels ---
	LabelGetBase                                  => "label:getBase",

	LabelGetURI                                   => "label:getUri",

	LabelGetWorkspace                             => "label:getWorkspace",

	// --- Lifecycle ---
	LifecycleAdvancePhase                         => "lifecycle:advancePhase",

	LifecycleGetPhase                             => "lifecycle:getPhase",

	LifecycleRequestShutdown                      => "lifecycle:requestShutdown",

	LifecycleSetPhase                             => "lifecycle:setPhase",

	LifecycleWhenPhase                            => "lifecycle:whenPhase",

	// --- Log (legacy / short) ---
	LogCreateLogger                               => "log:createLogger",

	LogRegisterLogger                             => "log:registerLogger",

	// --- Logger (current) ---
	LoggerCreateLogger                            => "logger:createLogger",

	LoggerCritical                                => "logger:critical",

	LoggerDebug                                   => "logger:debug",

	LoggerDeregisterLogger                        => "logger:deregisterLogger",

	LoggerError                                   => "logger:error",

	LoggerFlush                                   => "logger:flush",

	LoggerGetLevel                                => "logger:getLevel",

	LoggerGetRegisteredLoggers                    => "logger:getRegisteredLoggers",

	LoggerInfo                                    => "logger:info",

	LoggerLog                                     => "logger:log",

	LoggerRegisterLogger                          => "logger:registerLogger",

	LoggerSetLevel                                => "logger:setLevel",

	LoggerSetVisibility                           => "logger:setVisibility",

	LoggerTrace                                   => "logger:trace",

	LoggerWarn                                    => "logger:warn",

	// --- Menubar ---
	MenubarUpdateMenubar                          => "menubar:updateMenubar",

	// --- Model ---
	ModelClose                                    => "model:close",

	ModelGet                                      => "model:get",

	ModelGetAll                                   => "model:getAll",

	ModelOpen                                     => "model:open",

	ModelUpdateContent                            => "model:updateContent",

	// --- Native host ---
	NativeOpenExternal                            => "native:openExternal",

	NativeShowItemInFolder                        => "native:showItemInFolder",

	// --- Notifications ---
	NotificationEndProgress                       => "notification:endProgress",

	NotificationShow                              => "notification:show",

	NotificationShowProgress                      => "notification:showProgress",

	NotificationUpdateProgress                    => "notification:updateProgress",

	// --- Output channel ---
	OutputAppend                                  => "output:append",

	OutputAppendLine                              => "output:appendLine",

	OutputClear                                   => "output:clear",

	OutputCreate                                  => "output:create",

	OutputDispose                                 => "output:dispose",

	OutputReplace                                 => "output:replace",

	OutputShow                                    => "output:show",

	// --- Process ---
	ProcessGetMemoryInfo                          => "process:getMemoryInfo",

	// --- Progress ---
	ProgressBegin                                 => "progress:begin",

	ProgressEnd                                   => "progress:end",

	ProgressReport                                => "progress:report",

	// --- Search ---
	SearchFindFiles                               => "search:findFiles",

	SearchFindInFiles                             => "search:findInFiles",

	SearchCancel                                  => "search:cancel",

	SearchClearCache                              => "search:clearCache",

	// --- Storage ---
	StorageClose                                  => "storage:close",

	StorageDelete                                 => "storage:delete",

	StorageGet                                    => "storage:get",

	StorageGetItems                               => "storage:getItems",

	StorageIsUsed                                 => "storage:isUsed",

	StorageKeys                                   => "storage:keys",

	StorageOptimize                               => "storage:optimize",

	StorageSet                                    => "storage:set",

	StorageUpdateItems                            => "storage:updateItems",

	// Storage event-channel stubs (ack-only; delivery via Tauri events).
	StorageOnDidChangeItems                       => "storage:onDidChangeItems",

	StorageLogStorage                             => "storage:logStorage",

	// --- QuickInput (vscode.window.showQuickPick / showInputBox) ---
	QuickInputShowInputBox                        => "quickInput:showInputBox",

	QuickInputShowQuickPick                       => "quickInput:showQuickPick",

	// --- TextFile (editor working-copy surface) ---
	TextFileRead                                  => "textFile:read",

	TextFileWrite                                 => "textFile:write",

	TextFileSave                                  => "textFile:save",

	// --- WorkingCopy (dirty-state tracking) ---
	WorkingCopyGetAllDirty                        => "workingCopy:getAllDirty",

	WorkingCopyGetDirtyCount                      => "workingCopy:getDirtyCount",

	WorkingCopyIsDirty                            => "workingCopy:isDirty",

	WorkingCopySetDirty                           => "workingCopy:setDirty",

	// --- Terminal ---
	TerminalCreate                                => "terminal:create",

	TerminalDispose                               => "terminal:dispose",

	TerminalHide                                  => "terminal:hide",

	TerminalSendText                              => "terminal:sendText",

	TerminalShow                                  => "terminal:show",

	// --- Themes ---
	ThemesGetActive                               => "themes:getActive",

	ThemesGetColorTheme                           => "themes:getColorTheme",

	ThemesList                                    => "themes:list",

	ThemesSet                                    => "themes:set",

	// --- Update ---
	UpdateApplyUpdate                             => "update:applyUpdate",

	UpdateCheckForUpdates                         => "update:checkForUpdates",

	UpdateDownloadUpdate                          => "update:downloadUpdate",

	UpdateIsLatestVersion                         => "update:isLatestVersion",

	UpdateQuitAndInstall                          => "update:quitAndInstall",

	// --- URL handlers ---
	URLRegisterExternalURIOpener                  => "url:registerExternalUriOpener",

	// --- Workbench ---
	WorkbenchGetConfiguration                     => "workbench:getConfiguration",

	// --- Workspaces ---
	WorkspacesAddFolder                           => "workspaces:addFolder",

	WorkspacesAddRecentlyOpened                   => "workspaces:addRecentlyOpened",

	WorkspacesClearRecentlyOpened                 => "workspaces:clearRecentlyOpened",

	WorkspacesCreateUntitledWorkspace             => "workspaces:createUntitledWorkspace",

	WorkspacesDeleteUntitledWorkspace             => "workspaces:deleteUntitledWorkspace",

	WorkspacesEnterWorkspace                      => "workspaces:enterWorkspace",

	WorkspacesGetDirtyWorkspaces                  => "workspaces:getDirtyWorkspaces",

	WorkspacesGetFolders                          => "workspaces:getFolders",

	WorkspacesGetName                             => "workspaces:getName",

	WorkspacesGetRecentlyOpened                   => "workspaces:getRecentlyOpened",

	WorkspacesGetWorkspaceIdentifier              => "workspaces:getWorkspaceIdentifier",

	WorkspacesRemoveFolder                        => "workspaces:removeFolder",

	WorkspacesRemoveRecentlyOpened                => "workspaces:removeRecentlyOpened",

	// Workspace event-channel stubs (ack-only; delivery via Tauri events).
	WorkspacesOnDidChangeWorkspaceFolders         => "workspaces:onDidChangeWorkspaceFolders",

	WorkspacesOnDidChangeWorkspaceName            => "workspaces:onDidChangeWorkspaceName",

	// Additional VS Code workspace service methods.
	WorkspacesGetWorkspace                        => "workspaces:getWorkspace",

	WorkspacesGetWorkspaceFolders                 => "workspaces:getWorkspaceFolders",

	WorkspacesAddWorkspaceFolders                 => "workspaces:addWorkspaceFolders",

	WorkspacesRemoveWorkspaceFolders              => "workspaces:removeWorkspaceFolders",

	// --- Language features (dispatched to Cocoon via NodeDeferred) ---
	// These reach Mountain from Wind's TauriMainProcessService via the
	// `languages` channel prefix. Mountain's mod.rs defers them to Cocoon
	// when TierIPC=NodeDeferred. They are registered here so the Channel
	// registry logs "registered, no dispatch arm" instead of "Unknown".
	LanguagesGetAll                               => "languages:getAll",

	LanguagesGetLanguages                         => "languages:getLanguages",

	LanguagesGetEncodedLanguageID                 => "languages:getEncodedLanguageId",

	LanguageProvideInlineCompletions              => "language:provideInlineCompletions",

	// --- Tree view ---
	TreeGetChildren                               => "tree:getChildren",

	TreeReveal                                    => "tree:reveal",

	TreeSelectionChanged                          => "tree:selectionChanged",

	TreeCollapseElement                           => "tree:collapseElement",

	TreeExpandElement                             => "tree:expandElement",

	TreeVisibilityChanged                         => "tree:visibilityChanged",

	// --- SCM (Source Control Management) ---
	ScmCreateSourceControl                        => "scm:createSourceControl",

	ScmGetSourceControls                          => "scm:getSourceControls",

	ScmSetActiveProvider                          => "scm:setActiveProvider",

	// --- Debug ---
	DebugStartDebugging                           => "debug:startDebugging",

	DebugStopDebugging                            => "debug:stopDebugging",

	DebugGetSessions                              => "debug:getSessions",

	DebugGetBreakpoints                           => "debug:getBreakpoints",

	DebugAddBreakpoints                           => "debug:addBreakpoints",

	DebugRemoveBreakpoints                        => "debug:removeBreakpoints",

	// --- Tasks ---
	TasksExecuteTask                              => "tasks:executeTask",

	TasksGetTasks                                 => "tasks:getTasks",

	TasksGetTaskExecution                         => "tasks:getTaskExecution",

	// --- Authentication ---
	AuthGetSessions                               => "auth:getSessions",

	AuthCreateSession                             => "auth:createSession",

	AuthRemoveSession                             => "auth:removeSession",

	AuthValidateToken                             => "auth:validateToken",

		// --- Legacy wire-shape channels (non prefix:method) ---
		// `UserInterface.Show*Dialog` — dotted names mirrored from Cocoon→Mountain
		// gRPC; the Wind-side Files/Live.ts routes them through Tauri IPC today.
		// Both sides accept the dotted form.
		//
		// `mountain_get_status` — snake_case Tauri command.
		// Grouped at the tail so the eventual rename is a single block move.
	MountainGetStatus                             => "mountain_get_status",

	UserInterfaceShowOpenDialog                   => "UserInterface.ShowOpenDialog",

	UserInterfaceShowSaveDialog                   => "UserInterface.ShowSaveDialog",
}

impl Enum {
	/// Echo scheduler lane for this channel. See module-level docs for the
	/// classification rationale.
	pub fn Priority(&self) -> Priority::Enum {
		use Enum::*;

		match self {
			// --- Direct user action → High ---
			CommandsExecute
			| CocoonExtensionHostMessage
			| ExtensionsInstall
			| ExtensionsUninstall
			| ExtensionsReinstall
			| FileRead
			| FileReadBinary
			| FileReadFile
			| FileStat
			| FileExists
			| FileOpen
			| FileWrite
			| FileWriteBinary
			| FileWriteFile
			| FileDelete
			| FileCopy
			| FileMove
			| FileRename
			| FileMkdir
			| KeybindingLookup
			| MenubarUpdateMenubar
			| ModelUpdateContent
			| NativeOpenExternal
			| NativeShowItemInFolder
			| NotificationShow
			| NotificationShowProgress
			| NotificationUpdateProgress
			| NotificationEndProgress
			| TerminalCreate
			| TerminalSendText
			| TerminalShow
			| TerminalHide
			| TerminalDispose
			| WorkspacesEnterWorkspace
			| WorkspacesAddFolder
			| WorkspacesRemoveFolder
			| WorkspacesCreateUntitledWorkspace
			| WorkspacesDeleteUntitledWorkspace => Priority::Enum::High,

			// --- Background / deferrable → Low ---
			GitClone
			| GitFetch
			| GitPull
			| GitRevListCount
			| SearchFindFiles
			| SearchFindInFiles
			| LogCreateLogger
			| LogRegisterLogger
			| LoggerCreateLogger
			| LoggerCritical
			| LoggerDebug
			| LoggerDeregisterLogger
			| LoggerError
			| LoggerFlush
			| LoggerGetLevel
			| LoggerGetRegisteredLoggers
			| LoggerInfo
			| LoggerLog
			| LoggerRegisterLogger
			| LoggerSetLevel
			| LoggerSetVisibility
			| LoggerTrace
			| LoggerWarn
			| StorageOptimize
			| UpdateCheckForUpdates
			| UpdateDownloadUpdate
			| UpdateApplyUpdate
			| UpdateIsLatestVersion
			| UpdateQuitAndInstall
			| ExtensionsQuery
			| ExtensionsGetRecommendations
			| ExtensionsGetExtensions
			| ExtensionsGetExtensionsControlManifest
			| ExtensionsGetUninstalled
			| ExtensionsUpdateMetadata
			| DiagnosticLog
			| StorageOnDidChangeItems
			| StorageLogStorage
			| WorkspacesOnDidChangeWorkspaceFolders
			| WorkspacesOnDidChangeWorkspaceName => Priority::Enum::Low,

			// --- Everything else → Normal ---
			_ => Priority::Enum::Normal,
		}
	}
}

#[cfg(test)]
mod Tests {

	use std::str::FromStr;

	use super::{Enum, Priority};
	use crate::IPC::TypeScriptRegistry::{
		Compare,
		CompareAliased,
		CompareAliasedSource,
		CompareSource,
		Outcome,
		ScrapeTypeScriptWires,
	};

	/// The one property whose TypeScript spelling differs from the Rust
	/// variant while binding the same wire. Declared, never inferred.
	const ALIASES:&[(&str, &str)] =
		&[("LanguagesGetEncodedLanguageID", "LanguagesGetEncodedLanguageId")];

	/// The declaration as `(Variant, Wire)` pairs, in source order.
	fn Declared() -> Vec<(String, String)> {
		Enum::All()
			.iter()
			.map(|Variant| {
				(Variant.Name().to_string(), Variant.AsStr().to_string())
			})
			.collect()
	}

	#[test]
	fn RoundTrip() {
		for Variant in Enum::All() {
			let Wire = Variant.AsStr();

			let Parsed = Enum::from_str(Wire).expect("round-trip");

			assert_eq!(*Variant, Parsed, "{} failed round-trip", Wire);
		}
	}

	#[test]
	fn PriorityIsTotal() {
		// Every variant must match one of three classes; the `_` fallback
		// returning Normal guarantees totality, so this test just runs the
		// mapping on every variant to catch any future match panic.
		for Variant in Enum::All() {
			let _Class = Variant.Priority();
		}
	}

	#[test]
	fn UserActionIsHigh() {
		assert_eq!(Enum::CommandsExecute.Priority(), Priority::Enum::High);

		assert_eq!(Enum::ExtensionsInstall.Priority(), Priority::Enum::High);

		assert_eq!(Enum::TerminalSendText.Priority(), Priority::Enum::High);
	}

	#[test]
	fn BackgroundIsLow() {
		assert_eq!(Enum::SearchFindInFiles.Priority(), Priority::Enum::Low);

		assert_eq!(Enum::LoggerInfo.Priority(), Priority::Enum::Low);
	}

	#[test]
	fn RejectsUnknown() {
		assert!(Enum::from_str("nope:nope").is_err());

		assert!(Enum::from_str("").is_err());
	}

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

	/// Guards against drift between this Rust enum and its TS mirror at
	/// `Element/Wind/Source/IPC/Channel.ts`. Both files are hand-edited, so
	/// the test reads the TS registry object and asserts the complete
	/// variant-to-wire pairing, not merely that the two wire sets have the
	/// same members: a swapped mapping has identical membership.
	///
	/// A standalone Common checkout has no Wind sibling. That is
	/// `NotEvaluated`, never agreement - the cross-language check did not run.
	#[test]
	fn RustAndTypeScriptTablesAgree() {
		use std::path::PathBuf;

		let TSPath = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/IPC/Channel.ts");

		match CompareAliased(&TSPath, &Declared(), ALIASES) {
			Outcome::Agree => {},

			Outcome::NotEvaluated { Reason } => {
				println!("NotEvaluated: {Reason}");
			},

			Outcome::Drift(Drift) => {
				panic!(
					"Channel drift between Rust and TS:\n  only in Rust: \
					 {:?}\n  only in TS:   {:?}\n  mismatched:   {:?}",
					Drift.OnlyInRust, Drift.OnlyInTypeScript, Drift.Mismatched
				);
			},
		}
	}

	/// A swapped mapping keeps set equality and must still fail.
	#[test]
	fn WitnessDetectsASwappedMapping() {
		let Fixture = r#"
export default {
	A: "wire:b",

	B: "wire:a",
} as const satisfies Readonly<Record<string, string>>;

"#;

		let Expected = vec![
			("A".to_string(), "wire:a".to_string()),
			("B".to_string(), "wire:b".to_string()),
		];

		match CompareSource(Fixture, &Expected) {
			Outcome::Drift(Drift) => {
				assert!(Drift.OnlyInRust.is_empty());

				assert!(Drift.OnlyInTypeScript.is_empty());

				assert_eq!(Drift.Mismatched.len(), 2);
			},

			Other => panic!("expected name-level drift, got {Other:?}"),
		}

		// The aliased comparison must see the same defect when no alias is
		// declared: a swap keeps the set of wires identical.
		match CompareAliasedSource(Fixture, &Expected, &[]) {
			Outcome::Drift(Drift) => {
				assert_eq!(Drift.Mismatched.len(), 2);
			},

			Other => panic!("expected aliased drift, got {Other:?}"),
		}
	}

	/// A property rename that keeps the wire is not drift when the alias is
	/// declared, and is drift when it is not.
	#[test]
	fn WitnessHonoursADeclaredAlias() {
		let Fixture = r#"
export default {
	LanguagesGetEncodedLanguageId: "languages:getEncodedLanguageId",
} as const satisfies Readonly<Record<string, string>>;

"#;

		let Expected = vec![(
			"LanguagesGetEncodedLanguageID".to_string(),
			"languages:getEncodedLanguageId".to_string(),
		)];

		assert_eq!(
			CompareAliasedSource(Fixture, &Expected, ALIASES),
			Outcome::Agree
		);

		match CompareAliasedSource(Fixture, &Expected, &[]) {
			Outcome::Drift(Drift) => {
				assert_eq!(
					Drift.OnlyInRust,
					vec!["LanguagesGetEncodedLanguageID"]
				);

				assert_eq!(
					Drift.OnlyInTypeScript,
					vec!["LanguagesGetEncodedLanguageId"]
				);
			},

			Other => panic!("expected undeclared-alias drift, got {Other:?}"),
		}
	}

	/// A duplicate property on either side is a mismatch, not a silent win for
	/// whichever occurrence is read last.
	#[test]
	fn WitnessDetectsADuplicate() {
		let Fixture = r#"
export default {
	A: "wire:a",

	A: "wire:a",
} as const satisfies Readonly<Record<string, string>>;

"#;

		let Expected = vec![("A".to_string(), "wire:a".to_string())];

		match CompareSource(Fixture, &Expected) {
			Outcome::Drift(Drift) => {
				assert_eq!(Drift.Mismatched.len(), 1);

				assert_eq!(Drift.Mismatched[0].0, "A");
			},

			Other => panic!("expected drift, got {Other:?}"),
		}
	}

	/// A mirror that was never read is `NotEvaluated`, not `Agree`.
	#[test]
	fn WitnessReportsAbsenceAsNotEvaluated() {
		use std::path::PathBuf;

		let Missing = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/IPC/ThisFileDoesNotExist.ts");

		match Compare(&Missing, &Declared()) {
			Outcome::NotEvaluated { Reason } => {
				assert!(Reason.contains("ThisFileDoesNotExist.ts"), "{Reason}");
			},

			Other => panic!("expected NotEvaluated, got {Other:?}"),
		}
	}

	/// The scraper must not turn a comment into a channel. Proves the
	/// comment-stripping step works on both comment forms and on a doc
	/// comment that quotes a wire string in backticks.
	#[test]
	fn ScraperIgnoresCommentedOutChannels() {
		let Fixture = r#"
// Header prose that quotes a wire: `"header:example"` is not a channel.
export default {
	// RetiredChannel: "retired:channel",
	/* AlsoRetired: "also:retired", */
	// A doc line mentioning "doc:example" must not count either.
	LiveChannel: "live:channel",
} as const satisfies Readonly<Record<string, string>>;

"#;

		let Wires = ScrapeTypeScriptWires(Fixture);

		assert_eq!(
			Wires,
			vec!["live:channel".to_string()],
			"a comment contributed a phantom channel: {:?}",
			Wires
		);
	}
}

/// The scheduling lane a channel maps to.
pub mod Priority;
