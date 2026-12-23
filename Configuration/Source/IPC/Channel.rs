//! # IPC::Channel: the Wind <-> Mountain IPC channel registry
//!
//! ## Contract
//!
//! - `DefineChannels!` expands the variant -> wire table into `Enum` and its
//!   `Name`, `AsStr`, `All`, `Display` and `FromStr` implementations through
//!   the shared `IPC::Wire::DefineWireEnum!` generator.
//! - `Enum::Priority(&self) -> Priority::Enum` maps a channel to its Echo
//!   scheduler lane (`High` user action, `Low` background, `Normal` rest).
//! - `Enum::All() -> &'static [Self]` returns the variants in declaration order
//!   (mechanism: `DefineChannels!` macro).
//! - `MUST` keep every wire unique (mechanism: `UniqueWireStrings` test).
//! - `MUST` own the wire string for every channel shared with
//!   `Store::Vocabulary::IPC`: those constants mirror this table and MUST hold
//!   the same value (mechanism: `Common::Test::IPCVocabulary`,
//!   `Test/IPCVocabulary.rs`).
//! - Refuses an unknown wire string: `FromStr` returns `Err(String)` naming the
//!   wire (mechanism: `match` in `FromStr`).
//!
//! ## Limits
//!
//! - Does not validate the TypeScript mirror at run time; the
//!   `RustAndTypeScriptTablesAgree` test reports `NotEvaluated` when the Wind
//!   sibling is absent.
//! - Cannot reference `Store::Vocabulary::IPC` from the `DefineChannels!`
//!   table: `Store` sits below `Common`, and `Derive::Channel::Extract` and
//!   `Mountain::Lower::Protocol::Channel::Declared` read the `Variant =>
//!   "wire"` rows as source-level string literals.
//!
//! Because: the generator is shared in `IPC::Wire`; the local macro keeps the
//! table under the name the source extractors read.

/// Generates `Enum` and its wire impls through the shared `IPC::Wire` macro.
macro_rules! DefineChannels {

	($($Variant:ident => $Wire:literal,)* $(,)?) => {

		crate::DefineWireEnum! {
			Doc = "Enumerated IPC channel identifiers for Wind and Mountain calls.",

			From = Some("unknown IPC channel: {}"),

			$($Variant => $Wire,)*
		}
	};
}

DefineChannels! {

	// --- Cocoon bridge ---
	CocoonExtensionHostMessage                    => "cocoon:extensionHostMessage",

	CocoonNotify                                  => "cocoon:notify",

	CocoonRequest                                 => "cocoon:request",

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

	// --- Extension lock ---
	ExtensionLockAcquire                          => "extensionLock:acquire",

	ExtensionLockRelease                          => "extensionLock:release",

	// --- Download ---
	DownloadDownload                              => "download:download",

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

	ExtensionsZip                                 => "extensions:zip",

	// Singular compatibility alias rewritten by Mountain's dispatcher onto
	// the plural `extensions:*` family.
	ExtensionZIP                                  => "extension:zIP",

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

	// --- File managed settings ---
	FileManagedSettingsGetManagedSettings         => "fileManagedSettings:getManagedSettings",

	FileManagedSettingsGetRawManagedSettings      => "fileManagedSettings:getRawManagedSettings",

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

	GitPush                                       => "git:push",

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

	LabelGetWorkSpace                             => "label:getWorkspace",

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

	ModelRevert                                   => "model:revert",

	ModelSetEncoding                              => "model:setEncoding",

	ModelSetReadonly                              => "model:setReadonly",

	ModelUpdateContent                            => "model:updateContent",

	// --- Native host ---
	NativeOpenExternal                            => "native:openExternal",

	NativeShowItemInFolder                        => "native:showItemInFolder",

	NativeHostCloseWindow                         => "nativeHost:closeWindow",

	NativeHostGetEnvironmentPaths                 => "nativeHost:getEnvironmentPaths",

	NativeHostGetWebSocketConfig                  => "nativeHost:getWebSocketConfig",

	// --- Native managed settings ---
	NativeManagedSettingsGetManagedSettings       => "nativeManagedSettings:getManagedSettings",

	NativeManagedSettingsUpdatePolicyDefinitions  => "nativeManagedSettings:updatePolicyDefinitions",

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

	ProcessDestroyTunnel                          => "process:destroyTunnel",

	ProcessSetAddress                             => "process:setAddress",

	ProcessSetTunnelInUse                         => "process:setTunnelInUse",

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

	StorageGetValue                               => "storage:getValue",

	StorageUpdateItems                            => "storage:updateItems",

	// Storage ack-only event channels (no Mountain handler; delivery via
	// Tauri events).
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

	// --- Local PTY (Sky Bridge -> Mountain TerminalRouter) ---
	LocalPTYSetActive                             => "localPty:setActive",

	LocalPTYSetCwd                                => "localPty:setCwd",

	LocalPTYSetInteracted                         => "localPty:setInteracted",

	LocalPTYSetShellIntegrationActive             => "localPty:setShellIntegrationActive",

	LocalPTYShellExecutionEnd                     => "localPty:shellExecutionEnd",

	LocalPTYShellExecutionStart                   => "localPty:shellExecutionStart",

	// --- Themes ---
	ThemesGetActive                               => "themes:getActive",

	ThemesGetColorTheme                           => "themes:getColorTheme",

	ThemesList                                    => "themes:list",

	ThemesSet                                    => "themes:set",

	// --- Update ---
	UpdateApplyUpdate                             => "update:applyUpdate",

	UpdateCheckForUpdates                         => "update:checkForUpdates",

	UpdateDownloadUpdate                          => "update:downloadUpdate",

	UpdateGetInitialState                         => "update:_getInitialState",

	UpdateIsLatestVersion                         => "update:isLatestVersion",

	UpdateQuitAndInstall                          => "update:quitAndInstall",

	// --- URL handlers ---
	URLRegisterExternalURIOpener                  => "url:registerExternalUriOpener",

	// --- Workbench ---
	WorkbenchGetConfiguration                     => "workbench:getConfiguration",

	// --- Workspaces ---
	WorkSpacesAddFolder                           => "workspaces:addFolder",

	WorkSpacesAddRecentlyOpened                   => "workspaces:addRecentlyOpened",

	WorkSpacesClearRecentlyOpened                 => "workspaces:clearRecentlyOpened",

	WorkSpacesCreateUntitledWorkSpace             => "workspaces:createUntitledWorkspace",

	WorkSpacesDeleteUntitledWorkSpace             => "workspaces:deleteUntitledWorkspace",

	WorkSpacesEnterWorkSpace                      => "workspaces:enterWorkspace",

	WorkSpacesGetDirtyWorkSpaces                  => "workspaces:getDirtyWorkspaces",

	WorkSpacesGetFolders                          => "workspaces:getFolders",

	WorkSpacesGetName                             => "workspaces:getName",

	WorkSpacesGetRecentlyOpened                   => "workspaces:getRecentlyOpened",

	WorkSpacesGetWorkSpaceIdentifier              => "workspaces:getWorkspaceIdentifier",

	WorkSpacesRemoveFolder                        => "workspaces:removeFolder",

	WorkSpacesRemoveRecentlyOpened                => "workspaces:removeRecentlyOpened",

	// Workspace ack-only event channels (no Mountain handler; delivery via
	// Tauri events).
	WorkSpacesOnDidChangeWorkSpaceFolders         => "workspaces:onDidChangeWorkspaceFolders",

	WorkSpacesOnDidChangeWorkSpaceName            => "workspaces:onDidChangeWorkspaceName",

	// Additional VS Code workspace service methods.
	WorkSpacesGetWorkSpace                        => "workspaces:getWorkspace",

	WorkSpacesGetWorkSpaceFolders                 => "workspaces:getWorkspaceFolders",

	WorkSpacesAddWorkSpaceFolders                 => "workspaces:addWorkSpaceFolders",

	WorkSpacesRemoveWorkSpaceFolders              => "workspaces:removeWorkSpaceFolders",

	WorkspaceFind                                 => "workspace:find",

	WorkspaceFindFiles                            => "workspace:findFiles",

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
	SCMCreateSourceControl                        => "scm:createSourceControl",

	SCMGetSourceControls                          => "scm:getSourceControls",

	SCMSetActiveProvider                          => "scm:setActiveProvider",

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
		// `UserInterface.Show*Dialog` - dotted names mirrored from Cocoon
		// gRPC; the Wind-side Files/Live.ts routes them through Tauri IPC today.
		// Both sides accept the dotted form.
		//
		// `mountain_get_status` - snake_case Tauri command.
		// Grouped at the tail so the eventual rename is a single block move.
	MountainGetStatus                             => "mountain_get_status",

	UserInterfaceShowOpenDialog                   => "UserInterface.ShowOpenDialog",

	UserInterfaceShowSaveDialog                   => "UserInterface.ShowSaveDialog",

	DialogShowOpenDialog                          => "dialog:showOpenDialog",

	DialogShowSaveDialog                          => "dialog:showSaveDialog",

	NativeDialogParseDialogFilters                => "nativeDialog:parseDialogFilters",

	NativeDialogShowOpenDialog                    => "nativeDialog:showOpenDialog",

	// --- Mountain dispatch arms not previously in the registry ---
	// Every wire Mountain's `DispatchMatch.rs` handles belongs here; the list
	// was derived by comparing the two files.
	BrowserViewCloseDevTools                      => "browserView:closeDevTools",

	BrowserViewGetBrowserViews                    => "browserView:getBrowserViews",

	BrowserViewOpenDevTools                       => "browserView:openDevTools",

	BrowserViewUpdateConfiguration                => "browserView:updateConfiguration",

	BrowserViewUpdateWindowConfiguration          => "browserView:updateWindowConfiguration",

	BrowserViewUpdateKeybindings                  => "browserView:updateKeybindings",

	BrowserViewUpdateTheme                        => "browserView:updateTheme",

	MeteredConnectionSetIsBrowserConnectionMetered => "meteredConnection:SetIsBrowserConnectionMetered",

	CommandsExecuteCommand                        => "commands:executeCommand",

	CommandsGetCommands                           => "commands:getCommands",

	CommandsOnDidExecuteCommand                   => "commands:onDidExecuteCommand",

	CommandsOnDidRegisterCommand                  => "commands:onDidRegisterCommand",

	CommandsRegisterCommand                       => "commands:registerCommand",

	CommandsUnregisterCommand                     => "commands:unregisterCommand",

	ConfigurationGetValue                         => "configuration:getValue",

	ConfigurationOnDidChange                      => "configuration:onDidChange",

	ConfigurationUpdateValue                      => "configuration:updateValue",

	DiagnosticBootMarksResponse                   => "diagnostic:bootMarksResponse",

	DiagnosticGetBootMarks                        => "diagnostic:getBootMarks",

	EditorRevealRange                             => "editor:revealRange",

	EnvAsExternalURI                              => "env:asExternalUri",

	EnvResolveExternalURI                         => "env:resolveExternalUri",

	FileRenameFileAtomic                          => "file:renameFileAtomic",

	LanguageCancelRequest                         => "language:cancelRequest",

	LanguageGetLanguages                          => "language:getLanguages",

	LanguagePrepareCallHierarchy                  => "language:prepareCallHierarchy",

	LanguagePrepareDocumentPaste                  => "language:prepareDocumentPaste",

	LanguagePrepareRename                         => "language:prepareRename",

	LanguagePrepareTypeHierarchy                  => "language:prepareTypeHierarchy",

	LanguageProvideCallHierarchyIncomingCalls     => "language:provideCallHierarchyIncomingCalls",

	LanguageProvideCallHierarchyOutgoingCalls     => "language:provideCallHierarchyOutgoingCalls",

	LanguageProvideCodeActions                    => "language:provideCodeActions",

	LanguageProvideCodeLenses                     => "language:provideCodeLenses",

	LanguageProvideColorPresentations             => "language:provideColorPresentations",

	LanguageProvideCompletions                    => "language:provideCompletions",

	LanguageProvideDeclaration                    => "language:provideDeclaration",

	LanguageProvideDefinition                     => "language:provideDefinition",

	LanguageProvideDocumentColors                 => "language:provideDocumentColors",

	LanguageProvideDocumentFormattingEdits        => "language:provideDocumentFormattingEdits",

	LanguageProvideDocumentHighlights             => "language:provideDocumentHighlights",

	LanguageProvideDocumentLinks                  => "language:provideDocumentLinks",

	LanguageProvideDocumentOnDropEdits            => "language:provideDocumentOnDropEdits",

	LanguageProvideDocumentRangeFormattingEdits   => "language:provideDocumentRangeFormattingEdits",

	LanguageProvideDocumentRangeSemanticTokens    => "language:provideDocumentRangeSemanticTokens",

	LanguageProvideDocumentRangesFormattingEdits  => "language:provideDocumentRangesFormattingEdits",

	LanguageProvideDocumentSymbols                => "language:provideDocumentSymbols",

	LanguageProvideEvaluatableExpression          => "language:provideEvaluatableExpression",

	LanguageProvideFoldingRanges                  => "language:provideFoldingRanges",

	LanguageProvideHover                          => "language:provideHover",

	LanguageProvideImplementation                 => "language:provideImplementation",

	LanguageProvideInlayHints                     => "language:provideInlayHints",

	LanguageProvideInlineValues                   => "language:provideInlineValues",

	LanguageProvideLinkedEditingRanges            => "language:provideLinkedEditingRanges",

	LanguageProvideMultiDocumentHighlights        => "language:provideMultiDocumentHighlights",

	LanguageProvideNewSymbolNames                 => "language:provideNewSymbolNames",

	LanguageProvideOnTypeFormattingEdits          => "language:provideOnTypeFormattingEdits",

	LanguageProvidePasteEdits                     => "language:providePasteEdits",

	LanguageProvideReferences                     => "language:provideReferences",

	LanguageProvideRenameEdits                    => "language:provideRenameEdits",

	LanguageProvideSelectionRanges                => "language:provideSelectionRanges",

	LanguageProvideSemanticTokens                 => "language:provideSemanticTokens",

	LanguageProvideSignatureHelp                  => "language:provideSignatureHelp",

	LanguageProvideStructuralDiff                 => "language:provideStructuralDiff",

	LanguageProvideTypeDefinition                 => "language:provideTypeDefinition",

	LanguageProvideTypeHierarchySubtypes          => "language:provideTypeHierarchySubtypes",

	LanguageProvideTypeHierarchySupertypes        => "language:provideTypeHierarchySupertypes",

	LanguageProvideWorkspaceSymbols               => "language:provideWorkspaceSymbols",

	// --- Language feature resolve/release and inline-completion lifecycle ---
	LanguageFreeInlineCompletionsList             => "language:freeInlineCompletionsList",

	LanguageHandleInlineCompletionDidShow         => "language:handleInlineCompletionDidShow",

	LanguageHandleInlineCompletionEndOfLifetime   => "language:handleInlineCompletionEndOfLifetime",

	LanguageHandleInlineCompletionPartialAccept   => "language:handleInlineCompletionPartialAccept",

	LanguageHandleInlineCompletionRejection       => "language:handleInlineCompletionRejection",

	LanguageHandleInlineCompletionSetCurrentModelId => "language:handleInlineCompletionSetCurrentModelId",

	LanguageHandleInlineCompletionSetProviderOption => "language:handleInlineCompletionSetProviderOption",

	LanguageReleaseCallHierarchy                  => "language:releaseCallHierarchy",

	LanguageReleaseCodeActions                    => "language:releaseCodeActions",

	LanguageReleaseCodeLenses                     => "language:releaseCodeLenses",

	LanguageReleaseCompletionItems                => "language:releaseCompletionItems",

	LanguageReleaseDocumentLinks                  => "language:releaseDocumentLinks",

	LanguageReleaseDocumentOnDropEdits            => "language:releaseDocumentOnDropEdits",

	LanguageReleaseDocumentSemanticTokens         => "language:releaseDocumentSemanticTokens",

	LanguageReleaseHover                          => "language:releaseHover",

	LanguageReleaseInlayHints                     => "language:releaseInlayHints",

	LanguageReleasePasteEdits                     => "language:releasePasteEdits",

	LanguageReleaseSignatureHelp                  => "language:releaseSignatureHelp",

	LanguageReleaseTypeHierarchy                  => "language:releaseTypeHierarchy",

	LanguageReleaseWorkspaceSymbols               => "language:releaseWorkspaceSymbols",

	LanguageResolveCodeAction                     => "language:resolveCodeAction",

	LanguageResolveCodeLens                       => "language:resolveCodeLens",

	LanguageResolveCompletionItem                 => "language:resolveCompletionItem",

	LanguageResolveDocumentLink                   => "language:resolveDocumentLink",

	LanguageResolveDropEdit                       => "language:resolveDropEdit",

	LanguageResolveInlayHint                      => "language:resolveInlayHint",

	LanguageResolvePasteEdit                      => "language:resolvePasteEdit",

	LanguageResolveWorkspaceSymbol                => "language:resolveWorkspaceSymbol",

	LoggerSetLogLevel                             => "logger:setLogLevel",

	ProcessGetArch                                => "process:getArch",

	ProcessGetCPUInfo                             => "process:getCpuInfo",

	ProcessGetExecPath                            => "process:getExecPath",

	ProcessGetPid                                 => "process:getPid",

	ProcessGetPlatform                            => "process:getPlatform",

	UpdateApplySpecificUpdate                     => "update:_applySpecificUpdate",

	UpdateSetEarlyStagingDefault                  => "update:setEarlyStagingDefault",

	UpdateSetInternalOrg                          => "update:setInternalOrg",

	WindowGetActiveWindowCount                    => "window:getActiveWindowCount",

	WindowGetZoom                                  => "window:getZoom",

	WindowRevealRange                             => "window:revealRange",

	WindowSetTitle                                => "window:setTitle",

	WindowSetZoom                                  => "window:setZoom",

	WorkspaceOpenTextDocument                     => "workspace:openTextDocument",

	// --- Real Mountain handlers (burned down from the inert stub table) ---
	KeyboardLayoutGetData                         => "keyboardLayout:getKeyboardLayoutData",

	ExternalTerminalGetDefaultForPlatforms        => "externalTerminal:getDefaultTerminalForPlatforms",

	SignSign                                      => "sign:sign",

	SignCreateNewMessage                          => "sign:createNewMessage",

	SignValidate                                  => "sign:validate",

	UserDataProfilesGetProfiles                   => "userDataProfiles:getProfiles",

	WatcherSetVerboseLogging                      => "watcher:setVerboseLogging",

	URLHandlerRegisterHandler                     => "urlHandler:registerHandler",

	URLHandlerOpen                                => "urlHandler:open",

	URLHandlerCreate                              => "urlHandler:create",

	MCPManagementGetInstalled                     => "mcpManagement:getInstalled",

	MCPManagementInstall                          => "mcpManagement:install",

	MCPManagementUninstall                        => "mcpManagement:uninstall",

	MCPManagementGetGalleryServers                => "mcpManagement:getGalleryServers",

	MCPManagementGetLatest                        => "mcpManagement:getLatest",

	MCPWorkbenchManagementGetInstalled            => "mcpWorkbenchManagement:getInstalled",

	MCPWorkbenchManagementGetLocalServers         => "mcpWorkbenchManagement:getLocalServers",

	MCPWorkbenchManagementInstall                 => "mcpWorkbenchManagement:install",

	MCPWorkbenchManagementUninstall               => "mcpWorkbenchManagement:uninstall",

	MCPGalleryManifestGet                         => "mcpGalleryManifest:getMcpGalleryManifest",

	MCPGalleryManifestSet                         => "mcpGalleryManifest:setMcpGalleryManifest",

	NativeMCPDiscoveryHelperLoad                  => "NativeMcpDiscoveryHelper:load",

	WebviewSetIgnoreMenuShortcuts                 => "webview:setIgnoreMenuShortcuts",

	WebviewSetContextMenuVisible                  => "webview:setContextMenuVisible",

	WebviewHideReference                          => "webview:hideReference",

	WebviewShowReference                          => "webview:showReference",

	ProfileStorageListenerOnDidChange             => "profileStorageListener:onDidChange",

	ChecksumChecksum                              => "checksum:checksum",

	TelemetryAppenderLog                          => "telemetryAppender:log",

	TelemetryAppenderFlush                        => "telemetryAppender:flush",

	CustomEndpointTelemetryPublicLog              => "customEndpointTelemetry:publicLog",

	CustomEndpointTelemetryPublicLogError         => "customEndpointTelemetry:publicLogError",

	TestGetResults                                => "test:getResults",

	TestAddResult                                 => "test:addResult",

	TestClearResults                              => "test:clearResults",

	BrowserViewGroupGetBrowserViews              => "browserViewGroup:getBrowserViews",

	ExtensionGalleryManifestSet                  => "extensionGalleryManifest:setExtensionGalleryManifest",

	V8InspectProfilingStart                      => "v8InspectProfiling:startProfiling",

	V8InspectProfilingStop                       => "v8InspectProfiling:stopProfiling",

	DiagnosticsGetSystemInfo                      => "diagnostics:getSystemInfo",

	DiagnosticsGetPerformanceInfo                 => "diagnostics:getPerformanceInfo",

	DiagnosticsGetDiagnostics                     => "diagnostics:getDiagnostics",

	DiagnosticsGetWorkspaceFileExtensions         => "diagnostics:getWorkspaceFileExtensions",

	DiagnosticsReportWorkspaceStats               => "diagnostics:reportWorkspaceStats",

	LanguagePacksGetAvailable                     => "languagePacks:getAvailableLanguages",

	LanguagePacksGetInstalled                     => "languagePacks:getInstalledLanguages",

	LanguagePacksGetTranslationsURI               => "languagePacks:getBuiltInExtensionTranslationsUri",

	ExtensionTipsServiceImportant                 => "extensionTipsService:getImportantExecutableBasedTips",

	ExtensionTipsServiceOther                     => "extensionTipsService:getOtherExecutableBasedTips",

	ExtensionTipsServiceWorkspaces                => "extensionTipsService:getAllWorkSpacesTips",

	ExtensionTipsServiceConfig                    => "extensionTipsService:getConfigBasedTips",

	ExtensionTipsServiceForExecutable             => "extensionTipsService:getImportantExecutableBasedTipsForExecutable",

	LanguageDetectionDetect                       => "languageDetection:detectLanguage",

	LanguageDetectionHints                        => "languageDetection:provideLanguageDetectionHints",

	UserDataSyncUtilIgnoredSettings               => "userDataSyncUtil:resolveDefaultIgnoredSettings",

	UserDataSyncUtilKeybindings                   => "userDataSyncUtil:resolveUserKeybindings",

	UserDataSyncUtilFormatting                    => "userDataSyncUtil:resolveFormattingOptions",

	SharedWebContentExtractorReadImage            => "sharedWebContentExtractor:readImage",

	UserDataSyncGetInitialData                    => "userDataSync:_getInitialData",

	UserDataSyncAccountGetAccount                 => "userDataSyncAccount:getAccount",

	UserDataSyncStoreManagementGetInitialData     => "userDataSyncStoreManagement:_getInitialData",

	UserDataAutoSyncTriggerSync                   => "userDataAutoSync:triggerSync",

	UserDataSyncMachinesGetMachines               => "userDataSyncMachines:getMachines",

	IUserDataSyncResourceProviderGetProfiles      => "IUserDataSyncResourceProviderService:getRemoteSyncedProfiles",

	UtilityProcessWorkerCreate                    => "utilityProcessWorker:createWorker",

	UtilityProcessWorkerDispose                   => "utilityProcessWorker:disposeWorker",

	ProcessCreateTunnel                           => "process:createTunnel",

	ProcessStartTunnel                            => "process:startTunnel",

	RemoteTunnelGetStatus                         => "remoteTunnel:getTunnelStatus",

	RemoteTunnelGetMode                           => "remoteTunnel:getMode",

	PlaywrightInitialize                          => "playwright:__initialize",

	PlaywrightScreenshot                          => "playwright:screenshot",

	PolicySerialize                               => "policy:serialize",

	PolicyRegisterPolicyChange                    => "policy:registerPolicyChange",

	// --- Store::Vocabulary::IPC wires not previously in the registry ---
	// Every wire `Store::Vocabulary::IPC` names is declared here so Mountain's
	// dispatcher and the Wind mirror share one complete table. The vocabulary
	// constant spelling normalizes to the variant spelling
	// (`Common::Test::IPCVocabulary`).
	MountainInvoke                                => "MountainIPCInvoke",

	ExtensionsSetDisabled                         => "extensions:setDisabled",

	ExtensionsSetEnabled                          => "extensions:setEnabled",

	SearchFileSearch                              => "search:fileSearch",

	SearchOnDidChangeResult                       => "search:onDidChangeResult",

	SearchSearchFile                              => "search:searchFile",

	SearchSearchText                              => "search:searchText",

	SearchTextSearch                              => "search:textSearch",

	WorkspacesGetWorkSpaceName                    => "workspaces:getWorkSpaceName",

	// Extension host starter (prefix-matched by Mountain's dispatcher).
	ExtensionHostStarterCreateExtensionHost       => "extensionHostStarter:createExtensionHost",

	ExtensionHostStarterGetExitInfo               => "extensionHostStarter:getExitInfo",

	ExtensionHostStarterKill                      => "extensionHostStarter:kill",

	ExtensionHostStarterStart                     => "extensionHostStarter:start",

	ExtensionHostStarterWaitForExit               => "extensionHostStarter:waitForExit",

	// Local PTY service (prefix-matched by Mountain's dispatcher).
	LocalPTYAcknowledgeDataEvent                  => "localPty:acknowledgeDataEvent",

	LocalPTYAttachToProcess                       => "localPty:attachToProcess",

	LocalPTYCreateProcess                         => "localPty:createProcess",

	LocalPTYDetachFromProcess                     => "localPty:detachFromProcess",

	LocalPTYDispose                               => "localPty:dispose",

	LocalPTYFreePortKillProcess                   => "localPty:freePortKillProcess",

	LocalPTYGetBackendOS                          => "localPty:getBackendOS",

	LocalPTYGetDefaultSystemShell                 => "localPty:getDefaultSystemShell",

	LocalPTYGetEnvironment                        => "localPty:getEnvironment",

	LocalPTYGetLatency                            => "localPty:getLatency",

	LocalPTYGetPerformanceMarks                   => "localPty:getPerformanceMarks",

	LocalPTYGetProfiles                           => "localPty:getProfiles",

	LocalPTYGetRevivedPTYNewID                    => "localPty:getRevivedPtyNewId",

	LocalPTYGetTerminalLayoutInfo                 => "localPty:getTerminalLayoutInfo",

	LocalPTYInput                                 => "localPty:input",

	LocalPTYInstallAutoReply                      => "localPty:installAutoReply",

	LocalPTYListProcesses                         => "localPty:listProcesses",

	LocalPTYOrphanQuestionReply                   => "localPty:orphanQuestionReply",

	LocalPTYProcessBinary                         => "localPty:processBinary",

	LocalPTYReduceConnectionGraceTime             => "localPty:reduceConnectionGraceTime",

	LocalPTYRefreshProperty                       => "localPty:refreshProperty",

	LocalPTYResize                                => "localPty:resize",

	LocalPTYReviveTerminalProcesses               => "localPty:reviveTerminalProcesses",

	LocalPTYSerializeTerminalState                => "localPty:serializeTerminalState",

	LocalPTYSetTerminalLayoutInfo                 => "localPty:setTerminalLayoutInfo",

	LocalPTYShutdown                              => "localPty:shutdown",

	LocalPTYSpawn                                 => "localPty:spawn",

	LocalPTYStart                                 => "localPty:start",

	LocalPTYUninstallAllAutoReplies               => "localPty:uninstallAllAutoReplies",

	LocalPTYUpdateIcon                            => "localPty:updateIcon",

	LocalPTYUpdateProperty                        => "localPty:updateProperty",

	LocalPTYUpdateTitle                           => "localPty:updateTitle",

	LocalPTYWrite                                 => "localPty:write",

	// Native host service (prefix-matched by Mountain's dispatcher).
	NativeHostExit                                => "nativeHost:exit",

	NativeHostFindFreePort                        => "nativeHost:findFreePort",

	NativeHostFocusWindow                         => "nativeHost:focusWindow",

	NativeHostGetActiveWindowID                   => "nativeHost:getActiveWindowId",

	NativeHostGetCurrentThermalState              => "nativeHost:getCurrentThermalState",

	NativeHostGetCursorScreenPoint                => "nativeHost:getCursorScreenPoint",

	NativeHostGetOSColorScheme                    => "nativeHost:getOSColorScheme",

	NativeHostGetOSProperties                     => "nativeHost:getOSProperties",

	NativeHostGetOSStatistics                     => "nativeHost:getOSStatistics",

	NativeHostGetOSVirtualMachineHint             => "nativeHost:getOSVirtualMachineHint",

	NativeHostGetProcessID                        => "nativeHost:getProcessId",

	NativeHostGetSystemIdleState                  => "nativeHost:getSystemIdleState",

	NativeHostGetSystemIdleTime                   => "nativeHost:getSystemIdleTime",

	NativeHostGetWindowCount                      => "nativeHost:getWindowCount",

	NativeHostGetWindows                          => "nativeHost:getWindows",

	NativeHostHasClipboard                        => "nativeHost:hasClipboard",

	NativeHostHasWSLFeatureInstalled              => "nativeHost:hasWSLFeatureInstalled",

	NativeHostInstallShellCommand                 => "nativeHost:installShellCommand",

	NativeHostIsAdmin                             => "nativeHost:isAdmin",

	NativeHostIsFullScreen                        => "nativeHost:isFullScreen",

	NativeHostIsMaximized                         => "nativeHost:isMaximized",

	NativeHostIsOnBatteryPower                    => "nativeHost:isOnBatteryPower",

	NativeHostIsPortFree                          => "nativeHost:isPortFree",

	NativeHostIsPowerSaveBlockerStarted           => "nativeHost:isPowerSaveBlockerStarted",

	NativeHostIsRunningUnderARM64Translation      => "nativeHost:isRunningUnderARM64Translation",

	NativeHostIsWindowAlwaysOnTop                 => "nativeHost:isWindowAlwaysOnTop",

	NativeHostKillProcess                         => "nativeHost:killProcess",

	NativeHostLoadCertificates                    => "nativeHost:loadCertificates",

	NativeHostLookupAuthorization                 => "nativeHost:lookupAuthorization",

	NativeHostLookupKerberosAuthorization         => "nativeHost:lookupKerberosAuthorization",

	NativeHostMaximizeWindow                      => "nativeHost:maximizeWindow",

	NativeHostMergeAllWindowTabs                  => "nativeHost:mergeAllWindowTabs",

	NativeHostMinimizeWindow                      => "nativeHost:minimizeWindow",

	NativeHostMoveItemToTrash                     => "nativeHost:moveItemToTrash",

	NativeHostMoveWindowTabToNewWindow            => "nativeHost:moveWindowTabToNewWindow",

	NativeHostMoveWindowTop                       => "nativeHost:moveWindowTop",

	NativeHostNewWindowTab                        => "nativeHost:newWindowTab",

	NativeHostNotifyReady                         => "nativeHost:notifyReady",

	NativeHostOnDidChangeMaximizeState            => "nativeHost:onDidChangeMaximizeState",

	NativeHostOpenAgentsWindow                    => "nativeHost:openAgentsWindow",

	NativeHostOpenAuxiliaryWindow                 => "nativeHost:openAuxiliaryWindow",

	NativeHostOpenDevTools                        => "nativeHost:openDevTools",

	NativeHostOpenDevToolsWindow                  => "nativeHost:openDevToolsWindow",

	NativeHostOpenExternal                        => "nativeHost:openExternal",

	NativeHostPickFileAndOpen                     => "nativeHost:pickFileAndOpen",

	NativeHostPickFileFolderAndOpen               => "nativeHost:pickFileFolderAndOpen",

	NativeHostPickFolderAndOpen                   => "nativeHost:pickFolderAndOpen",

	NativeHostPickWorkspaceAndOpen                => "nativeHost:pickWorkspaceAndOpen",

	NativeHostPositionWindow                      => "nativeHost:positionWindow",

	NativeHostQuit                                => "nativeHost:quit",

	NativeHostReadClipboardBuffer                 => "nativeHost:readClipboardBuffer",

	NativeHostReadClipboardFindText               => "nativeHost:readClipboardFindText",

	NativeHostReadClipboardText                   => "nativeHost:readClipboardText",

	NativeHostReadImage                           => "nativeHost:readImage",

	NativeHostRelaunch                            => "nativeHost:relaunch",

	NativeHostReload                              => "nativeHost:reload",

	NativeHostResolveProxy                        => "nativeHost:resolveProxy",

	NativeHostSaveWindowSplash                    => "nativeHost:saveWindowSplash",

	NativeHostSetBackgroundThrottling             => "nativeHost:setBackgroundThrottling",

	NativeHostSetDocumentEdited                   => "nativeHost:setDocumentEdited",

	NativeHostSetMinimumSize                      => "nativeHost:setMinimumSize",

	NativeHostSetRepresentedFilename              => "nativeHost:setRepresentedFilename",

	NativeHostSetTitle                            => "nativeHost:setTitle",

	NativeHostSetWindowAlwaysOnTop                => "nativeHost:setWindowAlwaysOnTop",

	NativeHostShowItemInFolder                    => "nativeHost:showItemInFolder",

	NativeHostShowMessageBox                      => "nativeHost:showMessageBox",

	NativeHostShowNextWindowTab                   => "nativeHost:showNextWindowTab",

	NativeHostShowOpenDialog                      => "nativeHost:showOpenDialog",

	NativeHostShowPreviousWindowTab               => "nativeHost:showPreviousWindowTab",

	NativeHostShowSaveDialog                      => "nativeHost:showSaveDialog",

	NativeHostStartPowerSaveBlocker               => "nativeHost:startPowerSaveBlocker",

	NativeHostStopPowerSaveBlocker                => "nativeHost:stopPowerSaveBlocker",

	NativeHostToggleDevTools                      => "nativeHost:toggleDevTools",

	NativeHostToggleFullScreen                    => "nativeHost:toggleFullScreen",

	NativeHostToggleWindowAlwaysOnTop             => "nativeHost:toggleWindowAlwaysOnTop",

	NativeHostToggleWindowTabsBar                 => "nativeHost:toggleWindowTabsBar",

	NativeHostTriggerPaste                        => "nativeHost:triggerPaste",

	NativeHostUninstallShellCommand               => "nativeHost:uninstallShellCommand",

	NativeHostUnmaximizeWindow                    => "nativeHost:unmaximizeWindow",

	NativeHostUpdateTouchBar                      => "nativeHost:updateTouchBar",

	NativeHostUpdateWindowAccentColor             => "nativeHost:updateWindowAccentColor",

	NativeHostUpdateWindowControls                => "nativeHost:updateWindowControls",

	NativeHostWriteClipboardBuffer                => "nativeHost:writeClipboardBuffer",

	NativeHostWriteClipboardFindText              => "nativeHost:writeClipboardFindText",

	NativeHostWriteClipboardText                  => "nativeHost:writeClipboardText",

	// Remaining standalone wires.
	TerminalLayoutInfo                            => "terminal:layoutInfo",

	TextOpen                                      => "text:open",

	URLOpenExternal                               => "url:openExternal",
}

impl Enum {
	/// Echo scheduler lane for this channel: `High` for direct user action,
	/// `Low` for background work, `Normal` otherwise.
	pub fn Priority(&self) -> Priority::Enum {
		use Enum::*;

		match self {
			// --- Direct user action -> High ---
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
			| ModelRevert
			| ModelSetEncoding
			| ModelSetReadonly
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
			| WorkSpacesEnterWorkSpace
			| WorkSpacesAddFolder
			| WorkSpacesRemoveFolder
			| WorkSpacesCreateUntitledWorkSpace
			| WorkSpacesDeleteUntitledWorkSpace => Priority::Enum::High,

			// --- Background / deferrable -> Low ---
			GitClone
			| GitFetch
			| GitPull
			| GitRevListCount
			| SearchFindFiles
			| SearchFindInFiles
			| WorkspaceFind
			| WorkspaceFindFiles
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
			| WorkSpacesOnDidChangeWorkSpaceFolders
			| WorkSpacesOnDidChangeWorkSpaceName => Priority::Enum::Low,

			// --- Everything else -> Normal ---
			_ => Priority::Enum::Normal,
		}
	}
}

/// Proves the channel table round-trips, keeps wires unique and agrees with
/// the TypeScript mirror.
#[cfg(test)]
mod Test {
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
	const Aliases:&[(&str, &str)] =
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

	/// Every wire string parses back to its own variant.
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

	/// Every variant maps to a priority lane without panicking.
	#[test]
	fn PriorityIsTotal() {
		// Every variant must match one of three classes; the `_` fallback
		// returning Normal guarantees totality, so this test just runs the
		// mapping on every variant to catch any future match panic.
		for Variant in Enum::All() {
			let _Class = Variant.Priority();
		}
	}

	/// Direct user actions map to `High`.
	#[test]
	fn UserActionIsHigh() {
		assert_eq!(Enum::CommandsExecute.Priority(), Priority::Enum::High);

		assert_eq!(Enum::ExtensionsInstall.Priority(), Priority::Enum::High);

		assert_eq!(Enum::TerminalSendText.Priority(), Priority::Enum::High);
	}

	/// Background work maps to `Low`.
	#[test]
	fn BackgroundIsLow() {
		assert_eq!(Enum::SearchFindInFiles.Priority(), Priority::Enum::Low);

		assert_eq!(Enum::LoggerInfo.Priority(), Priority::Enum::Low);
	}

	/// An unknown or empty wire string is refused.
	#[test]
	fn RejectsUnknown() {
		assert!(Enum::from_str("nope:nope").is_err());

		assert!(Enum::from_str("").is_err());
	}

	/// No two variants share a wire string.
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

		match CompareAliased(
			&PathBuf::from(env!("CARGO_MANIFEST_DIR"))
				.join("../Wind/Source/IPC/Channel.ts"),
			&Declared(),
			Aliases,
		) {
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
		let Fixture = include_str!("Channel/Test/Swapped.ts");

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
		let Fixture = include_str!("Channel/Test/Aliased.ts");

		let Expected = vec![(
			"LanguagesGetEncodedLanguageID".to_string(),
			"languages:getEncodedLanguageId".to_string(),
		)];

		assert_eq!(
			CompareAliasedSource(Fixture, &Expected, Aliases),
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
		let Expected = vec![("A".to_string(), "wire:a".to_string())];

		match CompareSource(
			include_str!("Channel/Test/Duplicate.ts"),
			&Expected,
		) {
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
		let Wires =
			ScrapeTypeScriptWires(include_str!("Channel/Test/Commented.ts"));

		assert_eq!(
			Wires,
			vec!["live:channel".to_string()],
			"a comment contributed a phantom channel: {:?}",
			Wires
		);
	}

	/// Every wire Mountain's `DispatchMatch.rs` handles must be in the
	/// registry: a wire handled by Mountain but missing here cannot be named
	/// by any consumer and drifts silently.
	///
	/// An `Ack` reason (`Reason::New("Commands:EventAck")`) is the
	/// acknowledgement label, not an IPC wire, and is skipped; Mountain's
	/// dispatch wires are `Store::Vocabulary::IPC::*` constants plus the few
	/// lowercase literal match arms.
	///
	/// A standalone Common checkout has no Mountain sibling; that is
	/// `NotEvaluated`, never agreement.
	#[test]
	fn EveryMountainDispatchWireIsInTheRegistry() {
		let Path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
			"../Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 DispatchMatch.rs",
		);

		let Ok(Text) = std::fs::read_to_string(&Path) else {
			println!("NotEvaluated: {} is absent", Path.display());

			return;
		};

		let Known:std::collections::HashSet<String> = Enum::All()
			.iter()
			.map(|Variant| Variant.AsStr().to_string())
			.collect();

		let mut Missing:Vec<String> = Vec::new();

		let mut Rest = Text.as_str();

		while let Some(Start) = Rest.find('"') {
			let After = &Rest[Start + 1..];

			let Some(End) = After.find('"') else {
				break;
			};

			let Part = &After[..End];

			let Before = Rest[..Start].trim_end();

			Rest = &After[End + 1..];

			if Before.ends_with("Reason::New(") {
				continue;
			}

			let Some((Prefix, Method)) = Part.split_once(':') else {
				continue;
			};

			if !(Prefix
				.chars()
				.next()
				.is_some_and(|First| First.is_ascii_lowercase())
				&& Prefix.chars().all(|Each| Each.is_ascii_alphanumeric()))
				|| !(!Method.is_empty()
					&& Method.chars().all(|Each| {
						Each.is_ascii_alphanumeric() || Each == '_'
					})) {
				continue;
			}

			if !Known.contains(Part) {
				Missing.push(Part.to_string());
			}
		}

		Missing.sort();

		Missing.dedup();

		assert!(
			Missing.is_empty(),
			"Mountain dispatches wires missing from Channel.rs: {:?}",
			Missing
		);
	}
}

/// The scheduling lane a channel maps to.
pub mod Priority {
	//! # IPC::Channel::Priority: the scheduling lane
	//!
	//! ## Contract
	//!
	//! - `Enum` names the lanes `High`, `Normal` and `Low`.
	//! - `MUST NOT` couple to `Echo::Task::Priority`: this enum stays
	//!   dependency-free on Echo (mechanism: separate enum).
	//!
	//! ## Limits
	//!
	//! - Does not order lanes numerically; Mountain's `mountain_ipc_invoke`
	//!   wrapper maps `Enum` to `Echo::Task::Priority` at the single submit
	//!   site.

	/// The scheduling lanes, isolated from `Echo::Task::Priority` so Common
	/// stays dependency-free on Echo.
	#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
	pub enum Enum {
		/// Direct user action.
		High,

		/// Everything not classified as `High` or `Low`.
		Normal,

		/// Background or deferrable work.
		Low,
	}
}

/// Route metadata for the IPC channel-route resolver.
///
/// ## Contract
///
/// - `Alias: &[(&str, &str)]` maps a VS Code IPC channel id to a Mountain wire
///   prefix that differs from the channel id.
/// - `Predicate: &[&str]` names prefixes Mountain matches with a
///   `starts_with("prefix:")` predicate instead of a literal wire.
/// - `Tier: &[(&str, &str)]` maps a route prefix to the tier capability
///   (`Tier<Capability>`) that governs its IPC family.
/// - `Swallow: &[(&str, &str, &str)]` lists the `(Channel, Kind, Owner)`
///   provider policy rows: `Kind` is `Native` (swallow to `Owner`) or
///   `Discard`; `Derive::Provider` turns these rows into the store's provider
///   defaults.
/// - `MUST` keep all four tables mirrored in
///   `Element/Wind/Source/IPC/ChannelRouteMap.ts` (mechanism:
///   `RouteMirrorAgrees` test).
///
/// ## Limits
///
/// - Does not resolve a route; `ChannelRoute.ts` resolves renderer channels
///   through the mirror. A standalone Common checkout reports `NotEvaluated`
///   instead of agreement.
pub mod Route {
	/// Channel ids whose Mountain wire prefix differs from the channel id.
	pub const Alias:&[(&str, &str)] = &[
		("localFilesystem", "file"),
		("localFileSystem", "file"),
		("localGit", "git"),
		("extensionManagement", "extensions"),
		("extensionGallery", "extensions"),
		("browserViewGroup", "browserView"),
		("watcher", "file"),
	];

	/// Prefixes served by a `starts_with("prefix:")` predicate
	/// (`DispatchMatch.rs`) rather than a literal wire in the registry.
	pub const Predicate:&[&str] = &["extensionHostStarter", "localPty"];

	/// Prefixes whose IPC family is governed by a tier capability
	/// (`Tier<Capability>`): the Wind mirror projects this to
	/// `ChannelRouteTier` so the renderer's prefix → tier table is derived
	/// from the same rows the Mountain dispatcher gates on.
	pub const Tier:&[(&str, &str)] = &[
		("auth", "Auth"),
		("debug", "Debug"),
		("encryption", "Encryption"),
		("extensionHostStarter", "Debug"),
		("extensionhostdebugservice", "Debug"),
		("file", "FileSystem"),
		("git", "SCM"),
		("language", "LanguageFeatures"),
		("languages", "LanguageFeatures"),
		("localPty", "Terminal"),
		("model", "Model"),
		("nativeHost", "NativeHost"),
		("output", "OutputChannel"),
		("search", "Search"),
		("storage", "Storage"),
		("tasks", "Tasks"),
		("terminal", "Terminal"),
		("textFile", "Model"),
		("tree", "TreeView"),
	];

	/// `(Channel, Kind, Owner)` provider policy rows: the channel or channel
	/// prefix the renderer swallows, the provider kind (`Native` or
	/// `Discard`) and the Element or service that serves it. `Derive::Provider`
	/// projects these rows into the store's provider defaults; this table is
	/// the single declaration, never repeated by hand.
	pub const Swallow:&[(&str, &str, &str)] = &[
		("statusbar:set", "Native", "Wind"),
		("telemetry:*", "Discard", "Wind"),
		("MountainIPCInvoke", "Native", "Mountain"),
		("statusbar:", "Native", "Wind"),
		("$setStatusBarMessage", "Native", "Wind"),
		("$disposeStatusBarMessage", "Native", "Wind"),
		("scm:", "Native", "Cocoon"),
		("$scm:", "Native", "Cocoon"),
		("search:", "Native", "Mountain"),
		("workspace:find", "Native", "Mountain"),
		("terminal:", "Native", "Mountain"),
		("output:", "Native", "Mountain"),
		("sky:output", "Native", "Mountain"),
		("file:read", "Native", "Mountain"),
		("file:write", "Native", "Mountain"),
		("file:stat", "Native", "Mountain"),
		("file:delete", "Native", "Mountain"),
		("file:mkdir", "Native", "Mountain"),
		("file:readdir", "Native", "Mountain"),
		("notification:", "Native", "Wind"),
		("dialog:", "Native", "Mountain"),
		("showOpenDialog", "Native", "Mountain"),
		("showSaveDialog", "Native", "Mountain"),
		("quickInput:", "Native", "Wind"),
		("quickpick:", "Native", "Wind"),
		("keybinding:", "Native", "Wind"),
		("theme:", "Native", "Wind"),
		("workbenchTheme:", "Native", "Wind"),
		("configuration:", "Native", "Wind"),
		("telemetry:", "Discard", "Wind"),
		("extensionsGallery:", "Native", "Wind"),
		("extensionGallery:", "Native", "Wind"),
		("product:", "Native", "Mountain"),
	];
}

/// Proves `Route` matches its TypeScript mirror.
#[cfg(test)]
mod route_tests {
	use std::path::PathBuf;

	use super::Route;

	/// Guards against drift between `Route` and its TS mirror at
	/// `Element/Wind/Source/IPC/ChannelRouteMap.ts`. A standalone Common
	/// checkout has no Wind sibling: that is `NotEvaluated`, never agreement.
	#[test]
	fn RouteMirrorAgrees() {
		let At = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/IPC/ChannelRouteMap.ts");

		let Text = C!(Take_Ok(std::fs::read_to_string(&At), Each, _, {
			println!("NotEvaluated: {} missing", At.display());

			return;
		}));

		for (Channel, Prefix) in Route::Alias {
			assert!(
				Text.contains(&format!("	{Channel}: \"{Prefix}\"")),
				"route alias {Channel} -> {Prefix} missing from \
				 ChannelRouteMap.ts"
			);
		}

		let ExpectedPredicate = format!(
			"export const RoutePredicatePrefixes: readonly string[] = [{}];",
			Route::Predicate
				.iter()
				.map(|Each| format!("\"{Each}\""))
				.collect::<Vec<_>>()
				.join(", ")
		);

		for Prefix in Route::Predicate {
			assert!(
				ExpectedPredicate.contains(&format!("\"{Prefix}\"")),
				"route predicate prefix {Prefix} missing from \
				 ChannelRouteMap.ts"
			);
		}

		for (Prefix, Capability) in Route::Tier {
			assert!(
				Text.contains(&format!("	{Prefix}: \"{Capability}\"")),
				"route tier {Prefix} -> {Capability} missing from \
				 ChannelRouteMap.ts"
			);
		}

		for (Channel, Kind, Owner) in Route::Swallow {
			assert!(
				Text.contains(&format!(
					"\t\t\"{Channel}\",\n\t\t\"{Kind}\",\n\t\t\"{Owner}\"\n\t]"
				)),
				"route swallow {Channel} -> {Kind}/{Owner} missing from \
				 ChannelRouteMap.ts"
			);
		}

		let AliasSection = Text
			.split("export const RoutePredicatePrefixes")
			.next()
			.unwrap_or(&Text);

		let AfterPredicate = Text
			.split("export const RoutePredicatePrefixes")
			.nth(1)
			.unwrap_or("");

		let TierSection = AfterPredicate
			.split("export const ChannelRouteTier")
			.nth(1)
			.unwrap_or("");

		assert_eq!(
			AliasSection
				.lines()
				.filter(|Line| Line.starts_with('\t') && Line.contains(": \""))
				.count(),
			Route::Alias.len()
		);

		assert!(
			Text.contains(&ExpectedPredicate),
			"route predicate mirror is not the OXC-rendered array"
		);

		assert_eq!(
			TierSection
				.split("export const ChannelRouteSwallow")
				.next()
				.unwrap_or(TierSection)
				.lines()
				.filter(|Line| Line.starts_with('\t') && Line.contains(": \""))
				.count(),
			Route::Tier.len()
		);

		assert_eq!(
			Text.split("export const ChannelRouteSwallow")
				.nth(1)
				.unwrap_or("")
				.lines()
				.filter(|Line| Line.trim() == "[")
				.count(),
			Route::Swallow.len()
		);
	}
}
