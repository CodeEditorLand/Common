//! # FileSystem::Watcher: the recursive-watch contract
//!
//! Defines the abstract contract for a service that registers recursive
//! filesystem watchers backed by the host platform's native notification
//! mechanism (inotify / FSEvents / ReadDirectoryChangesW). Watch events are
//! streamed back to the extension host as `$fileWatcher:event` notifications
//! so language features, TS watch-mode, HMR, and prettier-on-save all keep
//! working without polling.
//!
//! Exports: `Trait`.

use std::path::PathBuf;

use async_trait::async_trait;

use crate::{Environment, Error::Common};

/// An abstract service contract for registering and cancelling recursive
/// filesystem watchers.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Register a new watcher. `Handle` is a caller-supplied identifier
	/// (e.g. `"watcher:7"`) that must be echoed back in every emitted event so
	/// the extension host can route events to the right subscriber.
	///
	/// # Parameters
	/// * `Handle`:      Caller-supplied watcher identifier.
	/// * `Root`:        Absolute path of the directory to watch.
	/// * `IsRecursive`: When `true`, observe children recursively.
	/// * `Pattern`:     Optional glob pattern (e.g. `**/*.ts`). When present,
	///   events whose path does not match the compiled pattern are dropped
	///   before crossing the IPC boundary - this is critical for performance
	///   under TypeScript-style extensions that register 10+ watchers per
	///   activation.
	async fn RegisterWatcher(
		&self,

		Handle:String,

		Root:PathBuf,

		IsRecursive:bool,

		Pattern:Option<String>,
	) -> Result<(), Common::Enum>;

	/// Cancel a watcher registered with `RegisterWatcher`. Unknown handles
	/// resolve to `Ok(())` so callers may safely call `dispose()` without
	/// tracking registration state.
	async fn UnregisterWatcher(
		&self,

		Handle:String,
	) -> Result<(), Common::Enum>;
}

/// A single watch event emitted from the underlying notifier.
pub mod Event;

/// The kind of event a watcher observed.
pub mod EventKind;
