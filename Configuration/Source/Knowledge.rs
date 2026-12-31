//! # Common::Knowledge: typed reader/projection surface over persisted Container/Carrier knowledge rows
//!
//! ## Contract
//!
//! - Exposes the one Store-owned typed reader and validation owner for the
//!   seven persisted Container/Carrier knowledge families (`Container`,
//!   `ContainerChannel`, `ContainerRoute`, `ContainerDelivery`,
//!   `ContainerFacet`, `ContainerPlaceholder`, `ContainerMeasurement`) plus
//!   `Audit` and `Project`.
//! - No table access, no parallel cache and no copied row model: consumers read
//!   the typed readers re-exported by `Common::Knowledge::Carrier`.
//!
//! ## Limits
//!
//! - Declaration and re-export only; row ownership, validation and projection
//!   live in `Substrate/Store/Source/Knowledge/Carrier`.

pub mod Carrier;
