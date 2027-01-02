//! # Transport::Policy::Row: the carrier, envelope-field and coalescing rows and their tables
//!
//! ## Contract
//!
//! - `TransportCarrierPolicy::Struct` with its `Table::Const` leaf carries one
//!   row per carrier in `Vocabulary::TransportCarrier::Enum::All` order.
//! - `EnvelopeField::Struct` with its `Table::Const` leaf carries one row per
//!   `(Vocabulary::TransportCarrier::Enum, Vocabulary::FieldRole::Enum)`.
//! - `CoalescingPolicy::Struct` with its `Table::Const` leaf carries one row
//!   per coalescable renderer channel.
//!
//! ## Limits
//!
//! - Row declarations and authored table data only; validation lives in
//!   `Validate`.

/// one carrier policy row and its table
#[path = "Row/TransportCarrierPolicy.rs"]
pub mod TransportCarrierPolicy;

/// one envelope field row and its table
#[path = "Row/EnvelopeField.rs"]
pub mod EnvelopeField;

/// one coalescable channel policy row and its table
#[path = "Row/CoalescingPolicy.rs"]
pub mod CoalescingPolicy;
