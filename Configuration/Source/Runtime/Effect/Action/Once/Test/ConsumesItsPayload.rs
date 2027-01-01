//! # Effect::Action::Once::Test::ConsumesItsPayload: the captured payload is moved into the operation

/// The captured payload is moved into the operation, not cloned: the
/// drop counter reaches zero exactly once, after execution.
#[test]
fn Fn() {

	let Drops = Arc::new(AtomicUsize::new(0));

	struct Payload(Arc<AtomicUsize>);

	impl Drop for Payload {
		fn drop(&mut self) { self.0.fetch_add(1, Ordering::SeqCst); }
	}

	let Owned = Payload(Arc::clone(&Drops));

	let Action = ActionOnce::<(), String, usize>::New(Box::new(move |_| {
		let Owned = Owned;

		Box::pin(async move {
			drop(Owned);

			Ok(1)
		})
	}));

	assert_eq!(Drops.load(Ordering::SeqCst), 0);

	tokio::runtime::Runtime::new()
		.expect("runtime")
		.block_on(Action.Execute(()))
		.expect("execute");

	assert_eq!(Drops.load(Ordering::SeqCst), 1);
}

use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};

use super::super::ActionOnce;
