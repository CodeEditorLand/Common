//! # Telemetry::EmitOTLPSpan::Rand: a per-span identifier
//!
//! Hashes the calling thread and the clock, so two spans emitted in the same
//! nanosecond on different threads still differ.
//!
//! Exports: `Fn` (crate-visible).

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
};

use super::Now;

pub(crate) fn Fn() -> u64 {
	let mut H = DefaultHasher::new();

	std::thread::current().id().hash(&mut H);

	Now::Fn().hash(&mut H);

	H.finish()
}
