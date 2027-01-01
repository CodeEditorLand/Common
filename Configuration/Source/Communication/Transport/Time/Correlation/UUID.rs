//! # Transport::Correlation::UUID: the default generator
//!
//! ## Contract
//!
//! - `CorrelationUUIDRow` implements `Generator::CorrelationGenerator`;
//!   `Generate() -> Type` mints a fresh UUID v4 string per call through the
//!   shared `Hosted::Identity::UUID::Mint` owner.
//!
//! ## Limits
//!
//! - `Generate` is infallible and does not check for collisions; uniqueness is
//!   probabilistic.

/// Default correlation ID generator using UUID v4.
pub struct CorrelationUUIDRow;

mod ImplTrait;

use crate::Transport::Correlation::Generator;
