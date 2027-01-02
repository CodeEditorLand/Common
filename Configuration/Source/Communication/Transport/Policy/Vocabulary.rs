//! # Transport::Policy::Vocabulary: the closed transport carrier and envelope vocabularies
//!
//! ## Contract
//!
//! - Declares `TransportCarrier`, `Framing`, `EnvelopeKind`, `Correlation`,
//!   `Cancellation`, `ErrorShape`, `Backpressure`, `Coalescing` and `FieldRole` as
//!   closed enums; each enum leaf declares `All` (table order) and `As_Str`
//!   (canonical spelling) method leaves.
//!
//! ## Limits
//!
//! - Pure vocabulary; no I/O, no state.

/// the closed transport set
#[path = "Vocabulary/TransportCarrier.rs"]
pub mod TransportCarrier;

/// how one carrier frames a message on its byte stream
#[path = "Vocabulary/Framing.rs"]
pub mod Framing;

/// which envelope schema a carrier carries
#[path = "Vocabulary/EnvelopeKind.rs"]
pub mod EnvelopeKind;

/// how a response is matched to its request
#[path = "Vocabulary/Correlation.rs"]
pub mod Correlation;

/// how an in-flight operation is cancelled
#[path = "Vocabulary/Cancellation.rs"]
pub mod Cancellation;

/// the error payload a carrier returns
#[path = "Vocabulary/ErrorShape.rs"]
pub mod ErrorShape;

/// what a slow consumer sees
#[path = "Vocabulary/Backpressure.rs"]
pub mod Backpressure;

/// how repeated notifications may be folded
#[path = "Vocabulary/Coalescing.rs"]
pub mod Coalescing;

/// the semantic role of one envelope field
#[path = "Vocabulary/FieldRole.rs"]
pub mod FieldRole;
