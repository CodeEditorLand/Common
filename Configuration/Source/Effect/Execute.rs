//! # Effect::Execute: run an effect against a runtime
//!
//! ## What this is
//!
//! Generic helper that takes a runtime and an effect and runs it through
//! `RunTime.Run`, with the `Requires` bound proving the environment provides
//! the capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: the runtime's `Run` returns the effect's own error; the
//!   bounds reject an environment that does not provide the capability.

use std::sync::Arc;

use super::{Action, RunTime};
use crate::{Environment::Requires, Error::Common};

/// A generic effect execution helper that takes a runtime and an effect, and
/// executes the effect using that runtime.
///
/// Provides a more concise and declarative syntax for running effects,
/// abstracting away the direct `RunTime.Run(Effect)` call and making the intent
/// of the code clearer.
///
/// # Example
///
/// ```ignore
/// // A function that reads a file using an effect.
/// async fn ReadMyFile(RunTime: Arc<impl RunTime::Trait>) ->
/// Result<Vec<u8>, Common::Enum> {
///     let ReadEffect =
///         FileSystem::ReadFile(PathBuf::from("/path/to/file.txt"));
///
///     Execute::Fn(RunTime, ReadEffect).await
/// }
/// ```
pub async fn Fn<TRunTime, TCapabilityProvider, TError, TOutput>(
	RunTime:Arc<TRunTime>,

	Effect:Action::Struct<Arc<TCapabilityProvider>, TError, TOutput>,
) -> Result<TOutput, TError>
where
	TRunTime: RunTime::Trait,
	TCapabilityProvider: ?Sized + Send + Sync + 'static,
	TRunTime::EnvironmentType: Requires::Trait<TCapabilityProvider>,
	TError: From<Common::Enum> + Send + Sync + 'static,
	TOutput: Send + Sync + 'static, {
	RunTime.Run(Effect).await
}
