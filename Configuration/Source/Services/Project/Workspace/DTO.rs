//! # Workspace::DTO: workspace folder, file-operation and text-diff DTOs
//!
//! ## Contract
//!
//! - `Folder::WorkspaceFolder::Struct`: a typed workspace folder (`URI`,
//!   `Name`, `Index`) replacing the legacy `(Url, String, usize)` tuple in new
//!   call sites.
//! - `Folder::WorkspaceFoldersChangeEvent::Struct`: the folders added and
//!   removed by one `onDidChangeWorkspaceFolders` notification.
//! - `FileEvent::FileCreateEvent::Struct`,
//!   `FileEvent::FileDeleteEvent::Struct`, `FileEvent::FileRenamePair::Struct`
//!   and `FileEvent::FileRenameEvent::Struct`: the `onWill*Files`/`onDid*Files`
//!   payloads.
//! - `TextDiff::TextDiffOptions::Struct`,
//!   `TextDiff::TextDiffInnerChange::Struct`,
//!   `TextDiff::TextDiffChange::Struct`, `TextDiff::TextDiffMove::Struct`,
//!   `TextDiff::TextDiffComplete::Struct` and
//!   `TextDiff::TextDiffResponse::Struct`: the `workspace.getTextDiff` result
//!   shapes.
//! - `Search::FindFiles2Options::Struct`: the `workspace.findFiles2` options
//!   shape.
//! - `Folder::WorkspaceEditUndoStep::Struct`: one step of
//!   `workspace.applyEditSequence`.
//! - `Folder::RemoteExecServer::Struct`: the `workspace.getRemoteExecServer`
//!   descriptor.
//! - `Search::SearchOptions::Struct`, `Search::FileSearchQuery::Struct`,
//!   `Search::FileSearchOptions::Struct`, `Search::TextSearchQuery::Struct`,
//!   `Search::TextSearchPreviewOptions::Struct`,
//!   `Search::TextSearchOptions::Struct`, `Search::TextSearchResult::Struct`
//!   and `Search::TextSearchComplete::Struct`: the file/text search provider
//!   invocation shapes.
//! - `Match::TextSearchRequestOptions::Struct`, `Match::ColumnRange::Struct`,
//!   `Match::CaptureGroup::Struct`, `Match::TextMatch::Struct` and
//!   `Match::FileMatch::Struct`: the `search:textSearch` provider wire shapes.
//!   `include` and `exclude` accept either one glob string or an array of
//!   strings (mechanism: `Match::DeGlobList::Fn`).
//! - `Folder::WorkspaceFolderRef::Struct`: the RPC workspace-folder wire shape
//!   (`uri`, `name`), distinct from the typed
//!   `Folder::WorkspaceFolder::Struct`.
//! - `MUST` serialize every field `camelCase` and use the
//!   `URLSerializationHelper` for single-URI fields (mechanism:
//!   `#[serde(rename_all = "camelCase")]` and `#[serde(with = ...)]`).
//! - `MUST` spell `Folder::WorkspaceFolderRef::Struct.URI` as `uri` (mechanism:
//!   `#[serde(rename = "uri")]`).
//! - `MUST NOT` renumber `Search::ExcludeSettingOptions::Enum`: it mirrors VS
//!   Code's enum (mechanism: `#[repr(u8)]` and fixed assignments).
//!
//! ## Limits
//!
//! - Does not validate glob patterns, ranges or edit payloads: they stay opaque
//!   `Value`s or plain strings.
//! - Does not model the `onWill*`/`onDid*` event subscription itself: events
//!   cross the Sky event channel.

/// workspace file-event payload DTOs
#[path = "DTO/FileEvent.rs"]
pub mod FileEvent;

/// text-search request, match and capture DTOs
#[path = "DTO/Match.rs"]
pub mod Match;

/// workspace.getTextDiff option and result DTOs
#[path = "DTO/TextDiff.rs"]
pub mod TextDiff;

/// workspace folder, edit and remote-exec metadata DTOs
#[path = "DTO/Folder.rs"]
pub mod Folder;

/// workspace file and text search query, option and result DTOs
#[path = "DTO/Search.rs"]
pub mod Search;
