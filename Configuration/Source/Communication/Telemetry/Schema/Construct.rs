//! # Telemetry::Schema::Construct: private typed row constructors for the authored tables
//!
//! ## Contract
//!
//! - `Text::Fn`, `Whole::Fn`, `Flag::Fn`: build a `Row::Property::Struct` row
//!   of the declared string, integer or boolean type.
//! - `Span::Fn`, `Point::Fn`: build a `Row::Event::Struct` row of the span or
//!   event kind.
//!
//! ## Limits
//!
//! - Private row-construction helpers for the authored tables; they add no
//!   public API.

/// string property row constructor
#[path = "Construct/Text.rs"]
pub mod Text;

/// integer property row constructor
#[path = "Construct/Whole.rs"]
pub mod Whole;

/// boolean property row constructor
#[path = "Construct/Flag.rs"]
pub mod Flag;

/// span event row constructor
#[path = "Construct/Span.rs"]
pub mod Span;

/// point event row constructor
#[path = "Construct/Point.rs"]
pub mod Point;
