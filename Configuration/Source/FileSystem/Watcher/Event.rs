//! # FileSystem::Watcher::Event: one observed change
//!
//! ## What this is
//!
//! A single watch event emitted from the underlying notifier: the watcher
//! handle, the change kind and the changed path.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct; the watcher owns event
//!   construction and the notifier owns delivery.

use std::path::PathBuf;

use super::EventKind;

/// A single watch event emitted from the underlying notifier.
#[derive(Debug, Clone)]
pub struct Struct {
	pub Handle:String,

	pub Kind:EventKind::Enum,

	pub Path:PathBuf,
}
