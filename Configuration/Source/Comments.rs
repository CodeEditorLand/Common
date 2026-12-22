//! # Comments: the comment-controller and comment-thread contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the `comments`
//!   namespace surface: `CreateCommentController`, `DisposeCommentController`,
//!   `CreateCommentThread`, `UpdateCommentThread`, `DisposeCommentThread` and
//!   `RegisterCommentThreadView`.
//! - `MUST` allocate controller and thread handles in the host and return
//!   them: each handle is an output, not an input (mechanism:
//!   `Result<u32, _>`).
//! - `MUST` carry thread ranges and comments as DTO values so a caller does
//!   not depend on a concrete comment model (mechanism: `Value` parameters).
//! - Refuses a failed comment operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not render comment threads or resolve comment anchors: the
//!   workbench and the extension host own rendering and tracking.
//! - Does not model comment-thread events (`onDidChangeCommentThreads`,
//!   `onDidChangeActiveCommentThread`); those cross the Sky event channel.
//! - Does not cover the comment-threads view beyond registration.

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};

/// Data transfer objects for the comment surface.
pub mod DTO;

/// The `comments` namespace contract for an environment component:
/// comment-controller lifecycle and comment-thread management.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Creates a comment controller and returns its handle.
	async fn CreateCommentController(
		&self,

		ID:String,

		Label:String,
	) -> Result<u32, Common::Enum>;

	/// Disposes the comment controller identified by `Handle`.
	async fn DisposeCommentController(
		&self,

		Handle:u32,
	) -> Result<(), Common::Enum>;

	/// Creates a comment thread on `URI` and returns its handle.
	async fn CreateCommentThread(
		&self,

		ControllerHandle:u32,

		URI:Url,

		Range:Value,

		Comments:Vec<Value>,
	) -> Result<u32, Common::Enum>;

	/// Applies a `DTO::CommentThreadUpdate` value to a comment thread.
	async fn UpdateCommentThread(
		&self,

		ThreadHandle:u32,

		Update:Value,
	) -> Result<(), Common::Enum>;

	/// Disposes the comment thread identified by `ThreadHandle`.
	async fn DisposeCommentThread(
		&self,

		ThreadHandle:u32,
	) -> Result<(), Common::Enum>;

	/// Registers a comment-thread view for a controller.
	async fn RegisterCommentThreadView(
		&self,

		ViewID:String,

		ControllerHandle:u32,
	) -> Result<(), Common::Enum>;
}
