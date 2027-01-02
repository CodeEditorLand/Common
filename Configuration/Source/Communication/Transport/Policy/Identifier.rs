//! # Transport::Policy::Identifier: the private identifier spelling helpers for the closed vocabularies
//!
//! ## Contract
//!
//! - One leaf per vocabulary enum maps each variant to its generated identifier
//!   spelling.
//!
//! ## Limits
//!
//! - Private spelling helpers for Policy; they add no public API and the authored
//!   policy uses the `As_Str` spellings.

/// identifier spelling of TransportCarrier
#[path = "Identifier/TransportCarrier.rs"]
pub mod TransportCarrier;

/// identifier spelling of Framing
#[path = "Identifier/Framing.rs"]
pub mod Framing;

/// identifier spelling of EnvelopeKind
#[path = "Identifier/EnvelopeKind.rs"]
pub mod EnvelopeKind;

/// identifier spelling of Correlation
#[path = "Identifier/Correlation.rs"]
pub mod Correlation;

/// identifier spelling of Cancellation
#[path = "Identifier/Cancellation.rs"]
pub mod Cancellation;

/// identifier spelling of ErrorShape
#[path = "Identifier/ErrorShape.rs"]
pub mod ErrorShape;

/// identifier spelling of Backpressure
#[path = "Identifier/Backpressure.rs"]
pub mod Backpressure;

/// identifier spelling of Coalescing
#[path = "Identifier/Coalescing.rs"]
pub mod Coalescing;

/// identifier spelling of FieldRole
#[path = "Identifier/FieldRole.rs"]
pub mod FieldRole;
