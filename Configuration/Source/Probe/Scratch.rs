//! # Common::Probe::Scratch: the platform-conventional scratch roots
//!
//! ## Contract
//!
//! - `Tmp:&str`: the primary absolute scratch root (`/tmp`).
//! - `Table:&[&str]`: absolute scratch roots (`/tmp`, `/private/tmp`,
//!   `/var/tmp`) that language servers write port-handoff, socket and lock
//!   files into, trusted as a prefix.
//! - `MUST` each row be an absolute path with no trailing slash (mechanism:
//!   `Path::starts_with` prefix comparison in the consumer).
//!
//! ## Limits
//!
//! - Does not include `${TMPDIR}`; the consumer reads that environment variable
//!   separately.
//! - The list is static; the table does not probe the filesystem.
//!
//! Because: `PathSecurity` listed the scratch roots by hand; one shared table
//! names the decision for every Element.

/// The primary absolute scratch root.
pub const Tmp:&str = "/tmp";

/// Absolute platform-conventional scratch roots.
pub const Table:&[&str] = &[Tmp, "/private/tmp", "/var/tmp"];
