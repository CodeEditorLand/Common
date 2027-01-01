//! # Workspace::DTO::Match: text-search request, match and capture DTOs

/// Deserialises a glob list sent as either one string or an array of strings.
///
/// Returns `None` when the field is absent, null, empty, or an empty array;
/// non-string array entries are dropped.
#[path = "Match/DeGlobList.rs"]
pub mod DeGlobList;

/// The `search:textSearch` provider-request options wire shape.
///
/// Distinct from the trait-level `TextSearchOptions::SearchTextSearchOptions`:
/// this mirrors the Mountain `SearchProvider` request payload, including
/// pagination, context lines and the Land-internal correlation fields.
#[path = "Match/TextSearchRequestOptions.rs"]
pub mod TextSearchRequestOptions;

#[path = "Match/ColumnRange.rs"]
pub mod ColumnRange;

#[path = "Match/CaptureGroup.rs"]
pub mod CaptureGroup;

/// One matching line with its preview, column ranges and context lines.
#[path = "Match/TextMatch.rs"]
pub mod TextMatch;

/// All matches for one file, keyed by its `file://` URI.
#[path = "Match/FileMatch.rs"]
pub mod FileMatch;
