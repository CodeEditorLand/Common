//! # FileSystem::Watcher::Event: one observed change
//!
//! ## Contract
//!
//! - `Struct` carries `Handle: String`, `Kind: EventKind::Enum` and `Path:
//!   PathBuf`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain data struct; the watcher owns event
//!   construction and the notifier owns delivery.

use std::path::PathBuf;

use super::EventKind;

/// A single watch event emitted from the underlying notifier.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The caller-supplied watcher identifier this event belongs to.
	pub Handle:String,

	/// The kind of change observed.
	pub Kind:EventKind::Enum,

	/// The path of the changed entry.
	pub Path:PathBuf,
}
