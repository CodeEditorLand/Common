//! # Common::Endpoint::Validate: refuse duplicate bindings and overrides
//!
//! ## Contract
//!
//! - `Fn(Rows) -> Result<(), Error>`: checks every row has non-empty `Service`,
//!   `Host`, `EnvironmentOverride`, `Protocol` and `Owner`, a default port
//!   above zero, and that services, default ports and environment names
//!   (override plus aliases) are each unique across the table.
//!
//! ## Limits
//!
//! - O(rows²); the table is a handful of rows.

use bbtree::unsync::BBTreeSet;

use super::{Error::EndpointErrorEnum as Error, Row::Row};

/// Validates the endpoint table.
pub fn Fn(Rows:&[Row]) -> Result<(), Error> {

	let mut Services:BBTreeSet<&str> = BBTreeSet::new();

	let mut Ports:BBTreeSet<u16> = BBTreeSet::new();

	let mut Environments:BBTreeSet<&str> = BBTreeSet::new();

	for Each in Rows {
		for (Name, Value) in [
			("Service", Each.Service),

			("Host", Each.Host),

			("EnvironmentOverride", Each.EnvironmentOverride),

			("Protocol", Each.Protocol),

			("Owner", Each.Owner),
		] {
			if Value.trim().is_empty() {
				return Err(Error::Empty_Field(format!("{Name}")));
			}
		}

		if Each.DefaultPort == 0 {
			return Err(Error::Invalid_Port(Each.Service.to_string()));
		}

		if !Services.insert(Each.Service) {
			return Err(Error::Duplicate_Service(Each.Service.to_string()));
		}

		if !Ports.insert(Each.DefaultPort) {
			return Err(Error::Duplicate_Binding(Each.DefaultPort));
		}

		for Name in std::iter::once(Each.EnvironmentOverride)
			.chain(Each.Aliases.iter().copied())

		{
			if Name.trim().is_empty() {
				return Err(Error::Empty_Field(format!(
					"EnvironmentOverride:{}",

					Each.Service
				)));
			}

			if !Environments.insert(Name) {
				return Err(Error::Duplicate_Override(Name.to_string()));
			}
		}
	}

	Ok(())
}
