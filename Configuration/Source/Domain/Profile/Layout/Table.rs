//! # Profile::Layout::Table: startup directory, seed-file and resource tables

/// The app-data-relative directories created at startup.
pub mod Dirs;

/// The app-data-relative files seeded with their default content when absent.
pub mod Files;

/// The default-profile JSON resource keys paired with their app-data-relative
/// paths.
pub mod Resources;
