//! # Workspace::DTO: workspace folder, file-operation and text-diff DTOs
//!
//! ## Contract
//!
//! - `Folder::WorkspaceFolder::FolderWorkspaceFolder`: a typed workspace folder
//!   (`URI`, `Name`, `Index`) replacing the legacy `(URL, String, usize)` tuple
//!   in new call sites.
//! - `Folder::WorkspaceFoldersChangeEvent::FolderWorkspaceFoldersChangeEvent`:
//!   the folders added and removed by one `onDidChangeWorkspaceFolders`
//!   notification.
//! - `FileEvent::FileCreateEvent::FileEventFileCreateEvent`,
//!   `FileEvent::FileDeleteEvent::FileEventFileDeleteEvent`,
//!   `FileEvent::FileRenamePair::FileEventFileRenamePair` and
//!   `FileEvent::FileRenameEvent::FileEventFileRenameEvent`: the
//!   `onWill*Files`/`onDid*Files` payloads.
//! - `TextDiff::TextDiffOptions::TextDiffTextDiffOptions`,
//!   `TextDiff::TextDiffInnerChange::TextDiffTextDiffInnerChange`,
//!   `TextDiff::TextDiffChange::TextDiffTextDiffChange`,
//!   `TextDiff::TextDiffMove::TextDiffTextDiffMove`,
//!   `TextDiff::TextDiffComplete::TextDiffTextDiffComplete` and
//!   `TextDiff::TextDiffResponse::TextDiffTextDiffResponse`: the
//!   `workspace.getTextDiff` result shapes.
//! - `Search::FindFiles2Options::SearchFindFiles2Options`: the
//!   `workspace.findFiles2` options shape.
//! - `Folder::WorkspaceEditUndoStep::FolderWorkspaceEditUndoStep`: one step of
//!   `workspace.applyEditSequence`.
//! - `Folder::RemoteExecServer::FolderRemoteExecServer`: the
//!   `workspace.getRemoteExecServer` descriptor.
//! - `Search::SearchOptions::SearchSearchOptions`,
//!   `Search::FileSearchQuery::SearchFileSearchQuery`,
//!   `Search::FileSearchOptions::SearchFileSearchOptions`,
//!   `Search::TextSearchQuery::SearchTextSearchQuery`,
//!   `Search::TextSearchPreviewOptions::SearchTextSearchPreviewOptions`,
//!   `Search::TextSearchOptions::SearchTextSearchOptions`,
//!   `Search::TextSearchResult::SearchTextSearchResult` and
//!   `Search::TextSearchComplete::SearchTextSearchComplete`: the file/text
//!   search provider invocation shapes.
//! - `Match::TextSearchRequestOptions::MatchTextSearchRequestOptions`,
//!   `Match::ColumnRange::MatchColumnRange`,
//!   `Match::CaptureGroup::MatchCaptureGroup`,
//!   `Match::TextMatch::MatchTextMatch` and `Match::FileMatch::MatchFileMatch`:
//!   the `search:textSearch` provider wire shapes. `include` and `exclude`
//!   accept either one glob string or an array of strings (mechanism:
//!   `Match::DeGlobList::Fn`).
//! - `Folder::WorkspaceFolderRef::FolderWorkspaceFolderRef`: the RPC
//!   workspace-folder wire shape (`uri`, `name`), distinct from the typed
//!   `Folder::WorkspaceFolder::FolderWorkspaceFolder`.
//! - `MUST` serialize every field `camelCase` and use the
//!   `URLSerializationHelper` for single-URI fields (mechanism:
//!   `#[serde(rename_all = "camelCase")]` and `#[serde(with = ...)]`).
//! - `MUST` spell `Folder::WorkspaceFolderRef::FolderWorkspaceFolderRef.URI` as
//!   `uri` (mechanism: `#[serde(rename = "uri")]`).
//! - `MUST NOT` renumber
//!   `Search::ExcludeSettingOptions::SearchExcludeSettingOptions`: it mirrors
//!   VS Code's enum (mechanism: `#[repr(u8)]` and fixed assignments).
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
