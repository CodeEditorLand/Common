//! # Probe::Root::Lookup::Resolve: Resolve a `Table` row, honouring its environment override when set

/// Resolve a `Root::Table::Const` row, honouring its environment override when
/// set.
pub fn Fn(Home: &Path, Suffix: &str) -> PathBuf {
	let Variable = match Suffix {
		super::super::Root::XdgConfig::Const => {
			Some(super::XdgConfigVariable::Const)
		},

		super::super::Root::XdgData::Const => {
			Some(super::XdgDataVariable::Const)
		},

		_ => None,
	};

	match Variable.and_then(|Name| Hosted::Environment::Read::String(Name)) {
		Some(Value) => PathBuf::from(Value),

		None => Home.join(Suffix),
	}
}

use std::path::{Path, PathBuf};
