//! # Workspace::DTO::Folder: workspace folder, edit and remote-exec metadata DTOs

/// One workspace folder in typed form.
pub mod WorkspaceFolder;

/// The folders added and removed by one workspace-folder change.
pub mod WorkspaceFoldersChangeEvent;

/// One step of `workspace.applyEditSequence`.
pub mod WorkspaceEditUndoStep;

/// The descriptor returned by `workspace.getRemoteExecServer`.
pub mod RemoteExecServer;

/// The RPC workspace-folder wire shape (`uri`, `name`).
///
/// Distinct from the typed `WorkspaceFolder::Struct` (`URI` as `Url` plus `Index`);
/// this matches the provider-side `RPC::Workspace::WorkspaceFolder::Struct::Struct`.
pub mod WorkspaceFolderRef;
