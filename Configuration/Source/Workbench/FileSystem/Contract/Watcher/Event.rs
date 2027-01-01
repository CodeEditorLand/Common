//! # FileSystem::Watcher::Event: one observed change
//!
//! ## Contract
//!
//! - `WatcherEventRow` carries `Handle: String`, `Kind:
//!   EventKind::WatcherEventKindEnum` and `Path: PathBuf`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain data struct; the watcher owns event
//!   construction and the notifier owns delivery.

/// A single watch event emitted from the underlying notifier.
#[derive(Debug, Clone)]
pub struct WatcherEventRow {
	/// The caller-supplied watcher identifier this event belongs to.
	pub Handle: String,

	/// The kind of change observed.
	pub Kind: EventKind::WatcherEventKindEnum,

	/// The path of the changed entry.
	pub Path: PathBuf,
}

use std::path::PathBuf;

use super::EventKind;
