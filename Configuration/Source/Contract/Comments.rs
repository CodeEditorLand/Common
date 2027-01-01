//! # Comments: the comment-controller and comment-thread contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the
//!   `comments` namespace surface: `CreateCommentController`,
//!   `DisposeCommentController`, `CreateCommentThread`, `UpdateCommentThread`,
//!   `DisposeCommentThread` and `RegisterCommentThreadView`.
//! - `GetCommentThreads`, `SetCommentThreadCollapsibleState`,
//!   `OnDidChangeCommentThreads` and `OnDidChangeActiveCommentThread` are
//!   provided methods with honest empty defaults or
//!   `Common::Enum::NotImplemented`.
//! - `MUST` allocate controller and thread handles in the host and return them:
//!   each handle is an output, not an input (mechanism: `Result<u32, _>`).
//! - `MUST` carry thread ranges and comments as DTO values so a caller does not
//!   depend on a concrete comment model (mechanism: `Value` parameters).
//! - Refuses a failed comment operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Mountain's `Environment::CommentsProvider` overrides the
//!   `GetCommentThreads`, `SetCommentThreadCollapsibleState` and `OnDid*`
//!   defaults over the comment controller/thread registries; the defaults above
//!   remain the contract for an environment without that provider.
//! - Does not render comment threads or resolve comment anchors: the workbench
//!   and the extension host own rendering and tracking.
//! - Does not deliver event payloads itself: the `OnDidChange*` subscriptions
//!   record a listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel.
//! - Does not cover the comment-threads view beyond registration.

/// Data transfer objects for the comment surface.
#[path = "Comments/DTO.rs"]
pub mod DTO;

/// The `comments` namespace contract for an environment component:
/// comment-controller lifecycle and comment-thread management.
#[async_trait]
pub trait ContractComments:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Creates a comment controller and returns its handle.
	async fn CreateCommentController(
		&self,

		ID: String,

		Label: String,
	) -> Result<u32, Common::ErrorCommon>;

	/// Disposes the comment controller identified by `Handle`.
	async fn DisposeCommentController(
		&self,

		Handle: u32,
	) -> Result<(), Common::ErrorCommon>;

	/// Creates a comment thread on `URI` and returns its handle.
	async fn CreateCommentThread(
		&self,

		ControllerHandle: u32,

		URI: Url,

		Range: Value,

		Comments: Vec<Value>,
	) -> Result<u32, Common::ErrorCommon>;

	/// Applies a `DTO::Thread::CommentThreadUpdate::ThreadCommentThreadUpdate`
	/// value to a comment thread.
	async fn UpdateCommentThread(
		&self,

		ThreadHandle: u32,

		Update: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Disposes the comment thread identified by `ThreadHandle`.
	async fn DisposeCommentThread(
		&self,

		ThreadHandle: u32,
	) -> Result<(), Common::ErrorCommon>;

	/// Registers a comment-thread view for a controller.
	async fn RegisterCommentThreadView(
		&self,

		ViewID: String,

		ControllerHandle: u32,
	) -> Result<(), Common::ErrorCommon>;

	/// Returns every comment thread owned by `ControllerHandle`.
	async fn GetCommentThreads(
		&self,

		ControllerHandle: u32,
	) -> Result<
		Vec<DTO::Thread::CommentThread::ThreadCommentThread>,
		Common::ErrorCommon,
	> {
		let _ = ControllerHandle;

		Ok(Vec::new())
	}

	/// Sets the collapsible state of the comment thread `ThreadHandle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire thread state.
	async fn SetCommentThreadCollapsibleState(
		&self,

		ThreadHandle: u32,

		State:DTO::Thread::CommentThreadCollapsibleState::ThreadCommentThreadCollapsibleState,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ThreadHandle, State);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Comments::SetCommentThreadCollapsibleState"
				.to_string(),
		})
	}

	/// Subscribes to `comments.onDidChangeCommentThreads` for
	/// `ListenerHandle`.
	async fn OnDidChangeCommentThreads(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Comments::OnDidChangeCommentThreads".to_string(),
		})
	}

	/// Subscribes to `comments.onDidChangeActiveCommentThread` for
	/// `ListenerHandle`.
	async fn OnDidChangeActiveCommentThread(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Comments::OnDidChangeActiveCommentThread".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};
