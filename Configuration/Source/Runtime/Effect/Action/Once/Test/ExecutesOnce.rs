//! # Effect::Action::Once::Test::ExecutesOnce: executing a one-shot action returns the wrapped function's result

/// Executing a one-shot action returns the wrapped function's result.
#[test]
fn Fn() {

	assert_eq!(
		tokio::runtime::Runtime::new().expect("runtime").block_on(
			ActionOnce::<u32, String, u32>::New(Box::new(|Value| {
				Box::pin(async move { Ok(Value + 1) })
			}))
			.Execute(41)
		),

		Ok(42)
	);
}

use super::super::ActionOnce;
