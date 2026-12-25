//! # Probe::Root::Lookup: XDG override variables and root resolution

/// Environment variable overriding `Root::XdgConfig::Const`.
pub mod XdgConfigVariable;

/// Environment variable overriding `Root::XdgData::Const`.
pub mod XdgDataVariable;

/// Resolve a `Root::Table::Const` row, honouring its environment override when
/// set.
pub mod Resolve;
