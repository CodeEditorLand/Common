//! # Effect::Action::Once::Test: one-shot action tests
//!
//! ## Contract
//!
//! - `ExecutesOnce`: executing a one-shot action returns the wrapped function's
//!   result.
//! - `ConsumesItsPayload`: the captured payload is moved into the operation,
//!   not cloned.

mod ExecutesOnce;

mod ConsumesItsPayload;
