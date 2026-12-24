//! # Transport::Selector::Build: construction and default priority order

/// Creates a new `TransportSelector` with default settings.
pub mod New;

/// Creates a new `TransportSelector` with custom environment detector.
pub mod WithDetector;

/// Gets the default priority order based on environment.
pub mod DefaultPriorityOrder;

/// `Default` is `New`.
pub mod ImplDefault;
