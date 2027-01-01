//! # IPC::Channel: the Wind <-> Mountain IPC channel registry
//!
//! ## Contract
//!
//! - `DefineChannels!` expands the variant -> wire table into `Enum` and its
//!   `Name`, `AsStr`, `All`, `Display` and `FromStr` implementations through
//!   the shared `IPC::Wire::DefineWireEnum!` generator.
//! - `DefineChannels!` also emits one Rust constant per wire in `Wire`
//!   (`Wire::<Variant>: &'static str`) and `Enum::Wire()`, an exhaustive match
//!   linking each variant to its generated constant, so a new table row cannot
//!   omit its constant and a stale arm is a compile error.
//! - `Enum::Priority(&self) -> Priority::ChannelPriorityEnum` maps a channel to
//!   its Echo scheduler lane (`High` user action, `Low` background, `Normal`
//!   rest).
//! - `Enum::All() -> &'static [Self]` returns the variants in declaration order
//!   (mechanism: `DefineChannels!` macro).
//! - `MUST` keep every wire unique (mechanism: `UniqueWireStrings` test).
//! - `MUST` own the wire string for every channel shared with
//!   `Store::Foundation::Vocabulary::IPC`: those constants mirror this table
//!   and MUST hold the same value (mechanism: `Common::Test::IPCVocabulary`,
//!   `Test/IPCVocabulary.rs`).
//! - Refuses an unknown wire string: `FromStr` returns `Err(String)` naming the
//!   wire (mechanism: `match` in `FromStr`).
//!
//! - `Route::Alias::Const`, `Route::Predicate::Const`, `Route::Tier::Const` and
//!   `Route::Swallow::Const` own the channel-route tables (the flat
//!   `Route::Alias`, `Route::Predicate`, `Route::Tier` and `Route::Swallow`
//!   aliases keep direct callers working).
//!
//! ## Limits
//!
//! - Does not validate the TypeScript mirror at run time: `Channel.ts`,
//!   `Channel.Constants.ts` and `Channel.Table.ts` are generated from this
//!   table by Maintain Codegen Sync and freshness-checked by the build; there
//!   is no hand-maintained mirror or source-text parity test.
//! - Cannot reference `Store::Foundation::Vocabulary::IPC` from the
//!   `DefineChannels!` table: `Store` sits below `Common`, and
//!   `Derive::Channel::Extract` and
//!   `Mountain::Lower::Protocol::Channel::Declared` read the `Variant =>
//!   "wire"` rows as source-level string literals. The `DefineChannels!` macro
//!   and its table therefore stay in this file.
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

		/// One generated Rust constant per IPC channel wire.
		pub mod Wire {
			$(
				#[doc = concat!("`", $Wire, "`")]
				pub const $Variant:&str = $Wire;
			)*
		}

		impl Enum {
			/// The generated `Wire` constant for this channel.
			pub const fn Wire(&self) -> &'static str {
				match self {
					$(Self::$Variant => Wire::$Variant,)*
				}
			}
		}

		/// One canonical `Notice<ChannelSubject>` Container row per authored IPC channel wire.
		pub fn Rows() -> Vec<crate::Notice::ChannelNotice> {
			Enum::All()
				.iter()
				.map(|Variant| {
					let Wire = Variant.Wire();

					let Channel = crate::Notice::Channel {
						ChannelKind:crate::Notice::ChannelKind::Enum::WindIpc,
						ChannelID:Wire.to_string(),
						Route:Wire.to_string(),
						Table:String::from("IPC"),
						Dispatch:String::from("IPC"),
						Policy:String::from("Wind"),
						Filter:String::new(),
						Subscriber:String::new(),
						Direction:String::from("Bidirectional"),
						Scope:String::from("IPC"),
						Correlation:String::new(),
						Sequence:0,
						Retention:String::new(),
						Backpressure:String::from("Bounded"),
						Ack:String::from("Reply"),
						Reply:String::from("Reply"),
						Wire:Wire.to_string(),
						Codec:String::from("JSON"),
						Event:String::new(),
						Message:Wire.to_string(),
						Priority:format!("{:?}", Variant.Priority()),
						Ordering:String::new(),
						Compression:String::new(),
						Transport_Hint:String::from("TauriIPC"),
					};

					Row(Wire.to_string(), Channel)
				})
				.collect()
		}
	};
}

/// Builds one canonical channel notice row with its Channel slot populated.
pub(crate) fn Row(
	ID: String,

	Channel: crate::Notice::Channel,
) -> crate::Notice::ChannelNotice {
	crate::Notice::ChannelNotice::From_Parts(
		ID,
		Channel.clone(),
		Default::default(),
		String::new(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Default::default(),
		Channel,
		Default::default(),
	)
}

/// One ContainerGraph view over the authored IPC channel rows, Sky event rows,
/// route links and route facets.
pub fn Graph() -> crate::Notice::ContainerGraph {
	let mut Graph = crate::Notice::ContainerGraph::New();

	for Row in Rows() {
		Graph.Containers.push(crate::Notice::ContainerRef::Resolved(
			Row.NoticeID.clone(),
			String::from("Channel"),
		));
	}

	for Row in super::SkyEvent::Rows() {
		Graph.Containers.push(crate::Notice::ContainerRef::Resolved(
			Row.NoticeID.clone(),
			String::from("SkyEvent"),
		));
	}

	for Link in Route::Links() {
		for Endpoint in [&Link.From, &Link.To] {
			if !Graph
				.Containers
				.iter()
				.any(|Each| Each.EntityID() == Some(Endpoint.as_str()))
			{
				Graph.Containers.push(crate::Notice::ContainerRef::Resolved(
					Endpoint.clone(),
					String::from("Route"),
				));
			}
		}

		Graph.Links.push(Link);
	}

	for Facet in Route::Facets() {
		Graph.Containers.push(crate::Notice::ContainerRef::Resolved(
			Facet.NoticeID.clone(),
			String::from("Facet"),
		));

		if !Graph
			.Containers
			.iter()
			.any(|Each| Each.EntityID() == Some(Facet.Body.Subject.as_str()))
		{
			Graph.Containers.push(crate::Notice::ContainerRef::Resolved(
				Facet.Body.Subject.clone(),
				String::from("Route"),
			));
		}
	}

	for Link in Route::Facet_Links() {
		Graph.Links.push(Link.Body);
	}

	Graph
}

/// One canonical Ontology `TypeRegistry` view over the authored IPC channel and
/// Sky event rows.
pub fn Type_Registry() -> crate::Notice::TypeRegistry {
	let Descriptors: Vec<crate::Notice::TypeDescriptor> = Rows()
		.into_iter()
		.chain(super::SkyEvent::Rows())
		.map(|Row| {
			crate::Notice::TypeDescriptor::New(
				Row.NoticeID.clone(),
				Row.Body.ChannelID.clone(),
				crate::Notice::TypeFamily::Enum::Process,
				crate::Notice::TypeCategory::Enum::Channel,
				crate::Notice::MetaType::Enum::Process,
			)
		})
		.collect();

	crate::Notice::TypeRegistry::From_Descriptors(Descriptors)
}

DefineChannels! {

	// --- Cocoon bridge ---
	CocoonExtensionActivated                     => "cocoon:extensionActivated",

	CocoonExtensionHostMessage                    => "cocoon:extensionHostMessage",

	CocoonExtensionHostReply                      => "cocoon:extensionHostReply",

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

	// --- GitHub (stock shared-process `github` channel; the `githubCredentials`
	//            reverse channel is served by the same credential owner in
	//            Mountain).
	GitHubAcquireAnonymousClient                  => "github:acquireAnonymousClient",

	GitHubAcquireClient                           => "github:acquireClient",

	GitHubReleaseClient                           => "github:releaseClient",

	GitHubRequest                                 => "github:request",

	GitHubCancelRequest                           => "github:cancelRequest",

	GitHubCredentialsResolveClient                => "githubCredentials:resolveClient",

	GitHubCredentialsGetToken                     => "githubCredentials:getToken",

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

	// --- Secrets ---
	// One workbench secret channel: `secrets:workbench` carries the
	// get/set/delete/keys operations over the OS keyring owner
	// (`Common::Secret::Provider::IPCProviderTrait`) scoped to the workbench secret
	// namespace. The browser workbench `ISecretStorageProvider` and the
	// route boot share this one wire.
	SecretsWorkbench                              => "secrets:workbench",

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

	LocalPTYSetCWD                                => "localPty:setCwd",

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

	TreeCheckboxChanged                           => "tree:checkboxChanged",

	TreeHasResolve                                => "tree:hasResolve",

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

	DebugAsDebugSourceURI                         => "debug:asDebugSourceUri",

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

	LanguageHandleInlineCompletionSetCurrentModelID => "language:handleInlineCompletionSetCurrentModelId",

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

	ProcessGetPID                                 => "process:getPid",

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

	PlaywrightInitialize                          => "playwright:__initialize",

	PlaywrightScreenshot                          => "playwright:screenshot",

	PolicySerialize                               => "policy:serialize",

	PolicyRegisterPolicyChange                    => "policy:registerPolicyChange",

	// --- Store::Foundation::Vocabulary::IPC wires not previously in the registry ---
	// Every wire `Store::Foundation::Vocabulary::IPC` names is declared here so Mountain's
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

	// Local transcription service (stock utility-process channel; Mountain's
	// typed backend answers the honest unavailable state while no on-device
	// speech engine exists).
	LocalTranscriptionGetModelStatus              => "localTranscription:getModelStatus",

	LocalTranscriptionImportModel                 => "localTranscription:importModel",

	LocalTranscriptionStart                       => "localTranscription:start",

	LocalTranscriptionPushAudio                   => "localTranscription:pushAudio",

	LocalTranscriptionStop                        => "localTranscription:stop",

	LocalTranscriptionCancel                      => "localTranscription:cancel",

	// Out-of-box model endpoint (Land-owned channel: the typed
	// `Chat/ModelEndpoint` contract; Mountain's `LanguageModelEndpoint`
	// host owner resolves the configured OpenAI-compatible endpoint and
	// performs the chat completion; an unconfigured endpoint stays the
	// honest unavailable state).
	LanguageModelEndpointDescribe                 => "languageModelEndpoint:describe",

	LanguageModelEndpointComplete                 => "languageModelEndpoint:complete",

	// Local PTY service (prefix-matched by Mountain's dispatcher).
	LocalPTYAcceptDetachInstanceReply             => "localPty:acceptDetachInstanceReply",

	LocalPTYAcknowledgeDataEvent                  => "localPty:acknowledgeDataEvent",

	LocalPTYAttachToProcess                       => "localPty:attachToProcess",

	LocalPTYClearBuffer                           => "localPty:clearBuffer",

	LocalPTYCreateProcess                         => "localPty:createProcess",

	LocalPTYDetachFromProcess                     => "localPty:detachFromProcess",

	LocalPTYDispose                               => "localPty:dispose",

	LocalPTYFreePortKillProcess                   => "localPty:freePortKillProcess",

	LocalPTYGetBackendOS                          => "localPty:getBackendOS",

	LocalPTYGetCWD                                => "localPty:getCwd",

	LocalPTYGetDefaultSystemShell                 => "localPty:getDefaultSystemShell",

	LocalPTYGetEnvironment                        => "localPty:getEnvironment",

	LocalPTYGetInitialCWD                         => "localPty:getInitialCwd",

	LocalPTYGetLatency                            => "localPty:getLatency",

	LocalPTYGetPerformanceMarks                   => "localPty:getPerformanceMarks",

	LocalPTYGetProfiles                           => "localPty:getProfiles",

	LocalPTYGetRevivedPTYNewID                    => "localPty:getRevivedPtyNewId",

	LocalPTYGetTerminalLayoutInfo                 => "localPty:getTerminalLayoutInfo",

	LocalPTYGetWSLPath                            => "localPty:getWslPath",

	LocalPTYInput                                 => "localPty:input",

	LocalPTYInstallAutoReply                      => "localPty:installAutoReply",

	LocalPTYListProcesses                         => "localPty:listProcesses",

	LocalPTYOrphanQuestionReply                   => "localPty:orphanQuestionReply",

	LocalPTYProcessBinary                         => "localPty:processBinary",

	LocalPTYReduceConnectionGraceTime             => "localPty:reduceConnectionGraceTime",

	LocalPTYRefreshProperty                       => "localPty:refreshProperty",

	LocalPTYRequestDetachInstance                 => "localPty:requestDetachInstance",

	LocalPTYResize                                => "localPty:resize",

	LocalPTYReviveTerminalProcesses               => "localPty:reviveTerminalProcesses",

	LocalPTYSendSignal                            => "localPty:sendSignal",

	LocalPTYSerializeTerminalState                => "localPty:serializeTerminalState",

	LocalPTYSetNextCommandID                      => "localPty:setNextCommandId",

	LocalPTYSetParentWindow                       => "localPty:setParentWindow",

	LocalPTYSetTerminalLayoutInfo                 => "localPty:setTerminalLayoutInfo",

	LocalPTYSetUnicodeVersion                     => "localPty:setUnicodeVersion",

	LocalPTYShutdown                              => "localPty:shutdown",

	LocalPTYShutdownAll                           => "localPty:shutdownAll",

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

/// The scheduling lane a channel maps to.
#[path = "Channel/Priority.rs"]
pub mod Priority;

/// Route metadata for the IPC channel-route resolver.
#[path = "Channel/Route.rs"]
pub mod Route;

/// Proves the channel table round-trips, keeps wires unique and agrees with
/// the TypeScript mirror.
#[cfg(test)]
#[path = "Channel/Test.rs"]
mod Test;
