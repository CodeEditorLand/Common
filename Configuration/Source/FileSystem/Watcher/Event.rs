//! # FileSystem::Watcher::Event: one observed change
//!
//! Exports: `Struct`.

use std::path::PathBuf;

use super::EventKind;

/// A single watch event emitted from the underlying notifier.
#[derive(Debug, Clone)]
pub struct Struct {
	pub Handle:String,

	pub Kind:EventKind::Enum,

	pub Path:PathBuf,
}
