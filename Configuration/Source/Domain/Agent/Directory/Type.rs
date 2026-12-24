//! # Agent::Directory::Type: prompt and agent path record types

/// One prompt or agent path reflected from the upstream pointer file.
///
/// The single record type shared by Rest's collector and Maintain's build.
pub mod Row;

/// One safeguard rule for a family and source pair.
pub mod Rule;

/// One path Land adds beside the upstream fact rows.
pub mod Extra;
