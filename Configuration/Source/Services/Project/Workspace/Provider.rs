//! # Workspace::Provider: the workspace contract
//!
//! ## Contract
//!
//! - `GetWorkSpaceFoldersInfo() -> Result<Vec<(URL, String, usize)>,
//!   Common::Enum>`: every open folder as `(FolderURI, FolderName,
//!   FolderIndex)`.
//! - `GetWorkSpaceFolderInfo(URIToMatch) -> Result<Option<(URL, String,
//!   usize)>, Common::Enum>`: the open folder containing `URIToMatch`, or
//!   `None`; the argument is a `URL`, not a path (mechanism: type).
//! - `GetWorkSpaceName() -> Result<Option<String>, Common::Enum>`: the current
//!   workspace's display name, or `None`.
//! - `GetWorkSpaceConfigurationPath() -> Result<Option<PathBuf>,
//!   Common::Enum>`: the workspace configuration file's path (for example a
//!   `.code-workspace` file), or `None`.
//! - `IsWorkSpaceTrusted() -> Result<bool, Common::Enum>`: whether the user
//!   trusts the current workspace.
//! - `RequestWorkSpaceTrust(Options) -> Result<bool, Common::Enum>`: prompts
//!   the user and returns their answer.
//! - `FindFilesInWorkSpace(IncludePatternDTO, ExcludePatternDTO, MaxResults,
//!   UseIgnoreFiles, FollowSymlinks) -> Result<Vec<URL>, Common::Enum>`: the
//!   files matching the include and exclude globs.
//! - `OpenFile(Path) -> Result<(), Common::Enum>`: asks the host to open a file
//!   path in an editor.
//! - `MUST` answer every operation as `Result<_, Common::Enum>`: `Ok(None)` is
//!   an absent value, not a failure (mechanism: `Result<Option<_>, ...>`).
//! - The extended `workspace` surface (`GetWorkSpaceFile`, `GetRootPath`,
//!   `GetTextDocuments`, `GetWorkSpaceFolder`, `AsRelativePath`,
//!   `IsResourceTrusted`, `FindTextInFiles`, `CreateFileSystemWatcher`,
//!   `OpenTunnel`, `GetTunnels`, `UpdateWorkspaceFolders` and the
//!   `Register*Provider` family) is declared with honest defaults: absent reads
//!   return `Ok(None)`/`Ok(Vec::new())` and unwired operations return
//!   `Common::Enum::NotImplemented`.
//! - The typed and proposed workspace surface (`GetWorkSpaceFolders`,
//!   `ResolveWorkSpaceFolder`, `GetTextDiff`, `GetRemoteExecServer`, `Decode`,
//!   `Encode`, `FindFiles2`, `ApplyEditSequence`, `OnWillSaveTextDocument`,
//!   `OnWillCreateFiles`, `OnDidCreateFiles`, `OnWillDeleteFiles`,
//!   `OnDidDeleteFiles`, `OnWillRenameFiles`, `OnDidRenameFiles`,
//!   `OnDidChangeWorkspaceFolders` and `OnDidGrantWorkspaceTrust`) is declared
//!   with honest defaults: absent reads return `Ok(None)`/`Ok(Vec::new())`,
//!   `GetWorkSpaceFolders` and `ResolveWorkSpaceFolder` derive typed DTOs from
//!   the tuple methods, and unwired operations return
//!   `Common::Enum::NotImplemented`.
//! - `InvokeFileSearchProvider`, `InvokeTextSearchProvider` and
//!   `OnDidChangeTunnels` are provided methods with honest defaults.
//!
//! ## Limits
//!
//! - Does not read or watch the filesystem: the host owns the folder layout and
//!   the search.
//! - Does not model `Options` or the glob patterns: they are opaque `Value`s.
//! - Does not guarantee a trust decision is persisted: `RequestWorkSpaceTrust`
//!   returns the answer of one prompt.
//! - Does not deliver event payloads itself: the `OnWill*`/`OnDid*`/
//!   `OnDidChangeTunnels` subscriptions record a listener handle (Mountain's
//!   records it in the reserved `SubscriptionProvider` registry, which is
//!   bookkeeping only) and event delivery is out-of-band through the Sky event
//!   channel and extension host proxies.
//!
//! Because: folders, trust state and configuration live in the host, so one
//! contract answers every question and no caller re-derives the layout.

/// The workspace contract for an environment component: folders, name,
/// configuration path, trust, file search and opening a file.
///
/// The primary interface for interacting with workspace folders, configuration
/// paths, trust settings, and for performing workspace-wide operations like
/// finding files.
#[async_trait]
pub trait WorkspaceProviderTrait:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Retrieves information about all currently open workspace folders.
	///
	/// # Returns
	/// A `Result` containing a vector of tuples, where each tuple is
	/// `(FolderURI, FolderName, FolderIndex)`.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the folder list.
	async fn GetWorkSpaceFoldersInfo(
		&self,
	) -> Result<Vec<(Url, String, usize)>, Common::ErrorCommon>;

	/// Retrieves information for the specific workspace folder that contains
	/// the given URI.
	///
	/// # Parameters
	/// * `URIToMatch`: The URI to find the containing folder for.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot resolve the folder.
	async fn GetWorkSpaceFolderInfo(
		&self,

		URIToMatch: Url,
	) -> Result<Option<(Url, String, usize)>, Common::ErrorCommon>;

	/// Gets the name of the current workspace.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the name.
	async fn GetWorkSpaceName(
		&self,
	) -> Result<Option<String>, Common::ErrorCommon>;

	/// Gets the path to the workspace configuration file (e.g., a
	/// `.code-workspace` file), if one exists.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the path.
	async fn GetWorkSpaceConfigurationPath(
		&self,
	) -> Result<Option<PathBuf>, Common::ErrorCommon>;

	/// Checks if the current workspace is trusted by the user.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the trust state.
	async fn IsWorkSpaceTrusted(&self) -> Result<bool, Common::ErrorCommon>;

	/// Prompts the user to grant or deny trust to the current workspace.
	///
	/// # Parameters
	/// * `Options`: Optional DTO with further information for the trust prompt.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot show the prompt.
	async fn RequestWorkSpaceTrust(
		&self,

		Options: Option<Value>,
	) -> Result<bool, Common::ErrorCommon>;

	/// Finds files within the workspace matching the given criteria.
	///
	/// # Parameters
	/// * `IncludePatternDTO`: A DTO representing the glob pattern to include.
	/// * `ExcludePatternDTO`: An optional DTO for files/folders to exclude.
	/// * `MaxResults`: An optional limit on the number of results to return.
	/// * `UseIgnoreFiles`: Whether to respect `.gitignore`-style ignore files.
	/// * `FollowSymlinks`: Whether to follow symbolic links during the search.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot run the search.
	async fn FindFilesInWorkSpace(
		&self,

		IncludePatternDTO: Value,

		ExcludePatternDTO: Option<Value>,

		MaxResults: Option<usize>,

		UseIgnoreFiles: bool,

		FollowSymlinks: bool,
	) -> Result<Vec<Url>, Common::ErrorCommon>;

	/// Requests that the host application open the specified file path in an
	/// editor.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot open the file.
	async fn OpenFile(&self, Path: PathBuf) -> Result<(), Common::ErrorCommon>;

	/// Returns the workspace file (for example a `.code-workspace` file), or
	/// `None` for a folder workspace.
	async fn GetWorkSpaceFile(
		&self,
	) -> Result<Option<Url>, Common::ErrorCommon> {
		Ok(None)
	}

	/// Returns the workspace root path, or `None` when there is no single
	/// root.
	async fn GetRootPath(&self) -> Result<Option<String>, Common::ErrorCommon> {
		Ok(None)
	}

	/// Returns the open text documents as opaque DTO values.
	async fn GetTextDocuments(
		&self,
	) -> Result<Vec<Value>, Common::ErrorCommon> {
		Ok(Vec::new())
	}

	/// Returns the workspace folder containing `URI`, or `None`.
	async fn GetWorkSpaceFolder(
		&self,

		URI: Url,
	) -> Result<Option<Value>, Common::ErrorCommon> {
		let _ = URI;

		Ok(None)
	}

	/// Returns `URI` relative to its workspace folder.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire relative-path formatting.
	async fn AsRelativePath(
		&self,

		URI: Url,

		IncludeWorkspaceFolder: bool,
	) -> Result<String, Common::ErrorCommon> {
		let _ = (URI, IncludeWorkspaceFolder);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::AsRelativePath".to_string(),
		})
	}

	/// Reports whether the resource at `URI` is trusted.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire per-resource trust.
	async fn IsResourceTrusted(
		&self,

		URI: Url,
	) -> Result<bool, Common::ErrorCommon> {
		let _ = URI;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::IsResourceTrusted".to_string(),
		})
	}

	/// Searches file contents across the workspace.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire text search.
	async fn FindTextInFiles(
		&self,

		Query: Value,

		Options: Value,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = (Query, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::FindTextInFiles".to_string(),
		})
	}

	/// Creates a file-system watcher and returns its handle.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire watcher handles.
	async fn CreateFileSystemWatcher(
		&self,

		GlobPattern: Value,

		IgnoreCreate: bool,

		IgnoreChange: bool,

		IgnoreDelete: bool,
	) -> Result<u32, Common::ErrorCommon> {
		let _ = (GlobPattern, IgnoreCreate, IgnoreChange, IgnoreDelete);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::CreateFileSystemWatcher".to_string(),
		})
	}

	/// Opens a tunnel and returns its descriptor.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire tunnels.
	async fn OpenTunnel(
		&self,

		Options: Value,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = Options;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OpenTunnel".to_string(),
		})
	}

	/// Returns every open tunnel.
	async fn GetTunnels(&self) -> Result<Vec<Value>, Common::ErrorCommon> {
		Ok(Vec::new())
	}

	/// Adds, removes or reorders workspace folders.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire folder updates.
	async fn UpdateWorkspaceFolders(
		&self,

		Start: u32,

		DeleteCount: u32,

		Added: Vec<Value>,
	) -> Result<bool, Common::ErrorCommon> {
		let _ = (Start, DeleteCount, Added);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::UpdateWorkspaceFolders".to_string(),
		})
	}

	/// Registers a file-system provider for `Scheme`.
	async fn RegisterFileSystemProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (Scheme, ProviderHandle, SideCarIdentifier, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterFileSystemProvider".to_string(),
		})
	}

	/// Registers a text-document content provider for `Scheme`.
	async fn RegisterTextDocumentContentProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (Scheme, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterTextDocumentContentProvider"
				.to_string(),
		})
	}

	/// Registers a task provider for `TaskType`.
	async fn RegisterTaskProvider(
		&self,

		TaskType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (TaskType, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterTaskProvider".to_string(),
		})
	}

	/// Registers a notebook serializer for `NotebookType`.
	async fn RegisterNotebookSerializer(
		&self,

		NotebookType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (NotebookType, ProviderHandle, SideCarIdentifier, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterNotebookSerializer".to_string(),
		})
	}

	/// Registers a remote-authority resolver for `AuthorityPrefix`.
	async fn RegisterRemoteAuthorityResolver(
		&self,

		AuthorityPrefix: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (AuthorityPrefix, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterRemoteAuthorityResolver"
				.to_string(),
		})
	}

	/// Registers a resource-label formatter.
	async fn RegisterResourceLabelFormatter(
		&self,

		FormatterID: String,

		Options: Value,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (FormatterID, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterResourceLabelFormatter"
				.to_string(),
		})
	}

	/// Registers a file-search provider for `Scheme`.
	async fn RegisterFileSearchProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (Scheme, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterFileSearchProvider".to_string(),
		})
	}

	/// Registers a text-search provider for `Scheme`.
	async fn RegisterTextSearchProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (Scheme, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterTextSearchProvider".to_string(),
		})
	}

	/// Registers a tunnel provider.
	async fn RegisterTunnelProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterTunnelProvider".to_string(),
		})
	}

	/// Registers a canonical-URI provider for `Scheme`.
	async fn RegisterCanonicalURIProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (Scheme, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterCanonicalURIProvider".to_string(),
		})
	}

	/// Registers an edit-session identity provider for `Scheme`.
	async fn RegisterEditSessionIdentityProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (Scheme, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterEditSessionIdentityProvider"
				.to_string(),
		})
	}

	/// Registers a port-attributes provider.
	async fn RegisterPortAttributesProvider(
		&self,

		PortSelector: Value,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (PortSelector, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterPortAttributesProvider"
				.to_string(),
		})
	}

	/// Registers a timeline provider for `Scheme`.
	async fn RegisterTimelineProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (Scheme, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterTimelineProvider".to_string(),
		})
	}

	/// Registers a workspace timeline provider.
	async fn RegisterWorkspaceTimelineProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterWorkspaceTimelineProvider"
				.to_string(),
		})
	}

	/// Registers an AI text-search provider.
	async fn RegisterAITextSearchProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::RegisterAITextSearchProvider".to_string(),
		})
	}

	/// Returns every open workspace folder as a typed
	/// `DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder`.
	///
	/// Defaults to mapping `GetWorkSpaceFoldersInfo` so an implementation
	/// that only wires the tuple method still answers the typed surface.
	async fn GetWorkSpaceFolders(
		&self,
	) -> Result<
		Vec<DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder>,
		Common::ErrorCommon,
	> {
		Ok(self
			.GetWorkSpaceFoldersInfo()
			.await?
			.into_iter()
			.map(|(URI, Name, Index)| {
				DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder {
					URI,
					Name,
					Index,
				}
			})
			.collect())
	}

	/// Resolves the typed workspace folder containing `URI`, or `None`.
	///
	/// Defaults to mapping `GetWorkSpaceFolderInfo`.
	async fn ResolveWorkSpaceFolder(
		&self,

		URI: Url,
	) -> Result<
		Option<DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder>,
		Common::ErrorCommon,
	> {
		Ok(self.GetWorkSpaceFolderInfo(URI).await?.map(|(URI, Name, Index)| {
			DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder {
				URI,
				Name,
				Index,
			}
		}))
	}

	/// Computes the line- and character-level diff between two documents.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire text diffing.
	async fn GetTextDiff(
		&self,

		OriginalURI: Url,

		ModifiedURI: Url,

		Options: Option<
			DTO::TextDiff::TextDiffOptions::TextDiffTextDiffOptions,
		>,
	) -> Result<
		DTO::TextDiff::TextDiffResponse::TextDiffTextDiffResponse,
		Common::ErrorCommon,
	> {
		let _ = (OriginalURI, ModifiedURI, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::GetTextDiff".to_string(),
		})
	}

	/// Returns the exec server for `Authority`, or `None` when local.
	async fn GetRemoteExecServer(
		&self,

		Authority: String,
	) -> Result<
		Option<DTO::Folder::RemoteExecServer::FolderRemoteExecServer>,
		Common::ErrorCommon,
	> {
		let _ = Authority;

		Ok(None)
	}

	/// Decodes `Content` bytes into text using the host's encoding settings.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire text decoding.
	async fn Decode(
		&self,

		Content: Value,

		Options: Option<Value>,
	) -> Result<String, Common::ErrorCommon> {
		let _ = (Content, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::Decode".to_string(),
		})
	}

	/// Encodes `Content` into bytes using the host's encoding settings.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire text encoding.
	async fn Encode(
		&self,

		Content: String,

		Options: Option<Value>,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = (Content, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::Encode".to_string(),
		})
	}

	/// Finds files matching several glob patterns with `findFiles2` options.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire the extended search.
	async fn FindFiles2(
		&self,

		Patterns: Vec<Value>,

		Options: Option<
			DTO::Search::FindFiles2Options::SearchFindFiles2Options,
		>,
	) -> Result<Vec<Url>, Common::ErrorCommon> {
		let _ = (Patterns, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::FindFiles2".to_string(),
		})
	}

	/// Atomically applies a sequence of workspace edits.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire sequenced edits.
	async fn ApplyEditSequence(
		&self,

		Steps: Vec<
			DTO::Folder::WorkspaceEditUndoStep::FolderWorkspaceEditUndoStep,
		>,
	) -> Result<bool, Common::ErrorCommon> {
		let _ = Steps;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::ApplyEditSequence".to_string(),
		})
	}

	/// Subscribes to `workspace.onWillSaveTextDocument` for `ListenerHandle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire document-save events.
	async fn OnWillSaveTextDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OnWillSaveTextDocument".to_string(),
		})
	}

	/// Subscribes to `workspace.onWillCreateFiles` for `ListenerHandle`.
	async fn OnWillCreateFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OnWillCreateFiles".to_string(),
		})
	}

	/// Subscribes to `workspace.onDidCreateFiles` for `ListenerHandle`.
	async fn OnDidCreateFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OnDidCreateFiles".to_string(),
		})
	}

	/// Subscribes to `workspace.onWillDeleteFiles` for `ListenerHandle`.
	async fn OnWillDeleteFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OnWillDeleteFiles".to_string(),
		})
	}

	/// Subscribes to `workspace.onDidDeleteFiles` for `ListenerHandle`.
	async fn OnDidDeleteFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OnDidDeleteFiles".to_string(),
		})
	}

	/// Subscribes to `workspace.onWillRenameFiles` for `ListenerHandle`.
	async fn OnWillRenameFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OnWillRenameFiles".to_string(),
		})
	}

	/// Subscribes to `workspace.onDidRenameFiles` for `ListenerHandle`.
	async fn OnDidRenameFiles(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OnDidRenameFiles".to_string(),
		})
	}

	/// Subscribes to `workspace.onDidChangeWorkspaceFolders` for
	/// `ListenerHandle`.
	async fn OnDidChangeWorkspaceFolders(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OnDidChangeWorkspaceFolders".to_string(),
		})
	}

	/// Subscribes to `workspace.onDidGrantWorkspaceTrust` for
	/// `ListenerHandle`.
	async fn OnDidGrantWorkspaceTrust(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OnDidGrantWorkspaceTrust".to_string(),
		})
	}

	/// Invokes the file-search provider registered for `Scheme`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire file-search providers.
	async fn InvokeFileSearchProvider(
		&self,

		Scheme: String,

		Query: DTO::Search::FileSearchQuery::SearchFileSearchQuery,

		Options: DTO::Search::FileSearchOptions::SearchFileSearchOptions,
	) -> Result<Vec<Url>, Common::ErrorCommon> {
		let _ = (Scheme, Query, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::InvokeFileSearchProvider".to_string(),
		})
	}

	/// Invokes the text-search provider registered for `Scheme`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire text-search providers.
	async fn InvokeTextSearchProvider(
		&self,

		Scheme: String,

		Query: DTO::Search::TextSearchQuery::SearchTextSearchQuery,

		Options: DTO::Search::TextSearchOptions::SearchTextSearchOptions,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = (Scheme, Query, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::InvokeTextSearchProvider".to_string(),
		})
	}

	/// Subscribes to tunnel changes for `ListenerHandle`.
	async fn OnDidChangeTunnels(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Workspace::OnDidChangeTunnels".to_string(),
		})
	}
}

use std::path::PathBuf;

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use super::DTO;
use crate::{Environment, Error::Common};
