//! # Common::Knowledge::Carrier: typed readers/projections over LibraryStore::Knowledge::Carrier rows
//!
//! ## Contract
//!
//! - Re-exports the single Store-owned typed reader/validation owner for the seven
//!   persisted Carrier knowledge families: `Container`, `ContainerChannel`,
//!   `ContainerRoute`, `ContainerDelivery`, `ContainerFacet`, `ContainerPlaceholder`,
//!   `ContainerMeasurement`, plus `Audit` (read-only law audit) and `Project`
//!   (canonical Carrier projection).
//! - `MUST NOT` access raw tables directly or add a parallel cache; every consumer
//!   reads these typed readers.
//!
//! ## Limits
//!
//! - Re-export only; behavior, validation and persistence remain in Store.

pub use Store::Knowledge::Carrier::{

	Audit,

	Container,

	ContainerChannel,

	ContainerDelivery,

	ContainerFacet,

	ContainerMeasurement,

	ContainerPlaceholder,

	ContainerRoute,

	Project,
};
