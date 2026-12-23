//! # Workspace::DTO: workspace folder, file-operation and text-diff DTOs
//!
//! ## Contract
//!
//! - `WorkspaceFolder`: a typed workspace folder (`URI`, `Name`, `Index`)
//!   replacing the legacy `(Url, String, usize)` tuple in new call sites.
//! - `WorkspaceFoldersChangeEvent`: the folders added and removed by one
//!   `onDidChangeWorkspaceFolders` notification.
//! - `FileCreateEvent`, `FileDeleteEvent`, `FileRenamePair` and
//!   `FileRenameEvent`: the `onWill*Files`/`onDid*Files` payloads.
//! - `TextDiffOptions`, `TextDiffInnerChange`, `TextDiffChange`,
//!   `TextDiffMove`, `TextDiffComplete` and `TextDiffResponse`: the
//!   `workspace.getTextDiff` result shapes.
//! - `FindFiles2Options`: the `workspace.findFiles2` options shape.
//! - `WorkspaceEditUndoStep`: one step of `workspace.applyEditSequence`.
//! - `RemoteExecServer`: the `workspace.getRemoteExecServer` descriptor.
//! - `SearchOptions`, `FileSearchQuery`, `FileSearchOptions`,
//!   `TextSearchQuery`, `TextSearchPreviewOptions`, `TextSearchOptions`,
//!   `TextSearchResult` and `TextSearchComplete`: the file/text search provider
//!   invocation shapes.
//! - `MUST` serialize every field `camelCase` and use the
//!   `URLSerializationHelper` for single-URI fields (mechanism:
//!   `#[serde(rename_all = "camelCase")]` and `#[serde(with = ...)]`).
//! - `MUST NOT` renumber `ExcludeSettingOptions`: it mirrors VS Code's enum
//!   (mechanism: `#[repr(u8)]` and fixed assignments).
//!
//! ## Limits
//!
//! - Does not validate glob patterns, ranges or edit payloads: they stay opaque
//!   `Value`s or plain strings.
//! - Does not model the `onWill*`/`onDid*` event subscription itself: events
//!   cross the Sky event channel.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;

/// One workspace folder in typed form.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceFolder {
	/// The folder's URI.
	#[serde(with = "URLSerializationHelper")]
	pub URI:Url,

	/// The folder's display name.
	pub Name:String,

	/// The folder's zero-based index in the workspace.
	pub Index:usize,
}

/// The folders added and removed by one workspace-folder change.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceFoldersChangeEvent {
	/// The folders added to the workspace.
	pub Added:Vec<WorkspaceFolder>,

	/// The folders removed from the workspace.
	pub Removed:Vec<WorkspaceFolder>,
}

/// The files a create event applies to.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileCreateEvent {
	/// The URIs of the files that are being or were created.
	pub Files:Vec<String>,
}

/// The files a delete event applies to.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileDeleteEvent {
	/// The URIs of the files that are being or were deleted.
	pub Files:Vec<String>,
}

/// One old/new URI pair of a rename event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileRenamePair {
	/// The URI before the rename.
	pub OldURI:String,

	/// The URI after the rename.
	pub NewURI:String,
}

/// The files a rename event applies to.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileRenameEvent {
	/// The old/new URI pairs that are being or were renamed.
	pub Files:Vec<FileRenamePair>,
}

/// Options for `workspace.getTextDiff`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffOptions {
	/// Whether leading and trailing whitespace changes are ignored.
	pub IgnoreTrimWhitespace:Option<bool>,

	/// Maximum computation time in milliseconds; `0` means no limit.
	pub MaxComputationTimeMs:Option<u32>,

	/// Whether moved text blocks are computed.
	pub ComputeMoves:Option<bool>,
}

/// One character-level change within a `TextDiffChange`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffInnerChange {
	/// The range in the original document.
	pub OriginalRange:Value,

	/// The range in the modified document.
	pub ModifiedRange:Value,
}

/// One line-level change between two documents.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffChange {
	/// The line range in the original document.
	pub OriginalRange:Value,

	/// The line range in the modified document.
	pub ModifiedRange:Value,

	/// The character-level changes within this line range change.
	pub InnerChanges:Option<Vec<TextDiffInnerChange>>,
}

/// One detected text move between two documents.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffMove {
	/// The line range in the original document that was moved.
	pub OriginalRange:Value,

	/// The line range in the modified document where the text moved to.
	pub ModifiedRange:Value,

	/// The changes within the moved text.
	pub Changes:Vec<TextDiffChange>,
}

/// Completion information for one text-diff computation.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffComplete {
	/// Whether both documents are byte-wise identical.
	pub Identical:bool,

	/// Whether the computation timed out and the result may be inaccurate.
	pub MayBeIncomplete:bool,

	/// The detected text moves; empty unless moves were requested.
	pub Moves:Vec<TextDiffMove>,
}

/// The complete result of `workspace.getTextDiff`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffResponse {
	/// The line-level changes between the two documents.
	pub Changes:Vec<TextDiffChange>,

	/// Completion information for the computation.
	pub Complete:TextDiffComplete,
}

/// Options for `workspace.findFiles2`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FindFiles2Options {
	/// The exclude glob patterns.
	pub Exclude:Option<Vec<Value>>,

	/// Which exclude settings to follow.
	pub UseExcludeSettings:Option<ExcludeSettingOptions>,

	/// The maximum number of results.
	pub MaxResults:Option<usize>,

	/// Which ignore files to follow.
	pub UseIgnoreFiles:Option<Value>,

	/// Whether symlinks are followed.
	pub FollowSymlinks:Option<bool>,

	/// Whether glob matching is case-insensitive.
	pub CaseInsensitive:Option<bool>,
}

/// Which exclude settings `findFiles2` follows.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ExcludeSettingOptions {
	/// Do not use any exclude settings.
	None = 1,

	/// Use the `files.exclude` setting.
	FilesExclude = 2,

	/// Use the `files.exclude` and `search.exclude` settings.
	SearchAndFilesExclude = 3,
}

/// One step of `workspace.applyEditSequence`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceEditUndoStep {
	/// The edit applied by this step.
	pub Edit:Value,

	/// Undo-stop metadata for this step.
	pub Metadata:Option<Value>,
}

/// The descriptor returned by `workspace.getRemoteExecServer`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RemoteExecServer {
	/// The remote authority the server belongs to.
	pub Authority:String,

	/// Whether an exec server is available for the authority.
	pub Available:bool,

	/// The opaque environment descriptor, when available.
	pub Environment:Option<Value>,
}

/// Options common to file and text search.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchOptions {
	/// The root folder to search within.
	pub Folder:String,

	/// The include glob patterns.
	pub Includes:Vec<String>,

	/// The exclude glob patterns.
	pub Excludes:Vec<String>,

	/// Whether ignore files are respected.
	pub UseIgnoreFiles:bool,

	/// Whether symlinks are followed.
	pub FollowSymlinks:bool,

	/// Whether global ignore files are respected.
	pub UseGlobalIgnoreFiles:bool,

	/// Whether parent-directory ignore files are respected.
	pub UseParentIgnoreFiles:bool,
}

/// The parameters of one file-search query.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FileSearchQuery {
	/// The search pattern matched against file paths.
	pub Pattern:String,
}

/// Options for one file search.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileSearchOptions {
	/// The shared search options.
	pub Search:SearchOptions,

	/// The maximum number of results.
	pub MaxResults:Option<u32>,

	/// The opaque session key.
	pub Session:Option<Value>,
}

/// The parameters of one text-search query.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextSearchQuery {
	/// The text pattern to search for.
	pub Pattern:String,

	/// Whether the pattern may match multiple lines.
	pub IsMultiline:Option<bool>,

	/// Whether the pattern is a regular expression.
	pub IsRegExp:Option<bool>,

	/// Whether the search is case-sensitive.
	pub IsCaseSensitive:Option<bool>,

	/// Whether only whole-word matches are returned.
	pub IsWordMatch:Option<bool>,
}

/// Preview-size options for one text search.
#[derive(
	Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq,
)]
#[serde(rename_all = "camelCase")]
pub struct TextSearchPreviewOptions {
	/// The maximum number of lines in the preview.
	pub MatchLines:u32,

	/// The maximum number of characters per line.
	pub CharsPerLine:u32,
}

/// Options for one text search.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextSearchOptions {
	/// The shared search options.
	pub Search:SearchOptions,

	/// The maximum number of results.
	pub MaxResults:u32,

	/// The preview-size options.
	pub PreviewOptions:Option<TextSearchPreviewOptions>,

	/// The maximum file size in bytes.
	pub MaxFileSize:Option<u64>,

	/// The encoding to interpret files with.
	pub Encoding:Option<String>,
}

/// One text-search result.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextSearchResult {
	/// The URI of the matching file.
	pub URI:String,

	/// The match range.
	pub Range:Option<Value>,

	/// The preview text.
	pub Preview:Option<Value>,
}

/// Completion information for one text search.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextSearchComplete {
	/// Whether the result limit was reached.
	pub LimitHit:bool,

	/// An optional message from the provider.
	pub Message:Option<String>,
}
