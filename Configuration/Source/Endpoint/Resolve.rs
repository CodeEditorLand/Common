//! # Common::Endpoint::Resolve: resolve one service port with overrides
//!
//! ## Contract
//!
//! - `Fn(Rows, Service, Lookup) -> Result<u16, Error>`: finds `Service`,
//!   validates the table, then tries `EnvironmentOverride` followed by each
//!   alias; a set value must parse as `1..=65535` or the call fails with
//!   `Invalid_Override`; with no value set the row's `DefaultPort` is returned.
//! - An unknown service is refused with `Unknown_Service`.
//!
//! ## Limits
//!
//! - The caller supplies `Lookup`; this owner never reads the process
//!   environment itself.

use super::{Error::Enum as Error, Row::Row, Validate};

/// Resolves the effective port for one service.
pub fn Fn<Lookup>(
	Rows:&[Row],

	Service:&str,

	Lookup:Lookup,
) -> Result<u16, Error>
where
	Lookup: Fn(&str) -> Option<String>, {

	Validate::Fn(Rows)?;

	let Row = Rows
		.iter()
		.find(|Each| Each.Service == Service)
		.ok_or_else(|| Error::Unknown_Service(Service.to_string()))?;

	for Name in std::iter::once(Row.EnvironmentOverride)
		.chain(Row.Aliases.iter().copied())

	{
		if let Some(Value) = Lookup(Name) {
			let Trimmed = Value.trim();

			if Trimmed.is_empty() {
				continue;
			}

			let Port = Trimmed
				.parse::<u16>()
				.ok()
				.filter(|Each| *Each > 0)
				.ok_or_else(|| {
					Error::Invalid_Override(format!("{Name}={Value}"))
				})?;

			return Ok(Port);
		}
	}

	Ok(Row.DefaultPort)
}
