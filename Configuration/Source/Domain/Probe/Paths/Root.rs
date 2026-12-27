//! # Common::Probe::Root: the home-relative application-support roots
//!
//! ## Contract
//!
//! - `Root::Table::Const:&[&str]`: home-relative roots that host Land's
//!   per-profile state (`Library/Application Support`, `.config`,
//!   `.local/share`), trusted only when the path carries a
//!   `Segment::SegmentPrefix::Const` component.
//! - `Root::Legacy::Const:&str`: the pre-rename home-relative root (`.land`),
//!   trusted unconditionally.
//! - `Segment::SegmentPrefix::Const:&str`: the component prefix
//!   (`land.editor.`) marking a directory Land itself provisioned.
//! - `Segment::MountainSegment::Const:&str`: the product segment (`mountain`)
//!   identifying Mountain's own provisioned directory under a
//!   `Segment::SegmentPrefix::Const` name.
//! - `Lookup::Resolve::Fn(Home:&Path, Suffix:&str) -> PathBuf`: resolves a
//!   `Root::Table::Const` row, returning the override environment value when
//!   set.
//! - `Root::AppName::Const:&str`: the product directory name (`Land`) appended
//!   to a resolved root when building a per-product path.
//! - `Root::WindowsProgramFiles::Const:&str`: the Windows `Program Files`
//!   fallback when the environment variable is unset.
//! - `MUST` each `Root::Table::Const` row be a home-relative suffix with no
//!   leading slash (mechanism: `Path::join` in `Lookup::Resolve::Fn`).
//!
//! ## Limits
//!
//! - Does not resolve symlinks or check existence; the consumer compares
//!   prefixes.
//! - The `${Lodge}` override and `~/.fiddee` root come from elsewhere.
//!
//! Because: `PathSecurity` built the `.land` / Application-Support / XDG root
//! list by hand; one shared table names the decision for every Element.

/// home-relative application-support roots and table
pub mod Root;

/// Land-provisioned path segment names
pub mod Segment;

/// XDG override variables and root resolution
pub mod Lookup;
