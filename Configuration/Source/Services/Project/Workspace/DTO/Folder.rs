//! # Workspace::DTO::Folder: workspace folder, edit and remote-exec metadata DTOs

/// One workspace folder in typed form.
#[path = "Folder/WorkspaceFolder.rs"]
pub mod WorkspaceFolder;

/// The folders added and removed by one workspace-folder change.
#[path = "Folder/WorkspaceFoldersChangeEvent.rs"]
pub mod WorkspaceFoldersChangeEvent;

/// One step of `workspace.applyEditSequence`.
#[path = "Folder/WorkspaceEditUndoStep.rs"]
pub mod WorkspaceEditUndoStep;

/// The descriptor returned by `workspace.getRemoteExecServer`.
#[path = "Folder/RemoteExecServer.rs"]
pub mod RemoteExecServer;

/// The RPC workspace-folder wire shape (`uri`, `name`).
///
/// Distinct from the typed `WorkspaceFolder::FolderWorkspaceFolder` (`URI` as
/// `URL` plus `Index`); this matches the provider-side
/// `RPC::Workspace::WorkspaceFolder::FolderWorkspaceFolder::Struct`.
#[path = "Folder/WorkspaceFolderRef.rs"]
pub mod WorkspaceFolderRef;
