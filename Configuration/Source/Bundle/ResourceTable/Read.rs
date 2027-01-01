//! # Bundle::ResourceTable::Read: read and validate one resource table
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Table>`: reads the JSON document at `At`, parses it
//!   as a `Table` and runs `Validate::Fn` before returning it. The parsed table
//!   is cached by file stamp through `Hosted::Scan::File::Parsed` (persistent
//!   shared scan cache when a workspace root is bound or resolvable).
//! - Refuses a read, parse or validation failure as `Err` (mechanism:
//!   `anyhow`).
//!
//! ## Limits
//!
//! - It trusts the document's row metadata; it does not read the source or
//!   destination files.

/// Read and validate one resource table document.
pub fn Fn(At:&Path) -> Result<Table> {

	Hosted::Scan::Cache::Ensure_Bound(At);

	let Scanned = Hosted::Scan::File::Parsed::<Result<Table, String>>(
		"common-resource-table",

		At,

		|Text| {
			let Table:Table = serde_json::from_str(Text).map_err(|Each| {
				anyhow!("resource table parse {}: {Each}", At.display())
					.to_string()
			})?;

			super::Validate::Fn(&Table).map_err(|Each| Each.to_string())?;

			Ok(Table)
		},
	)
	.map_err(|Each| anyhow!("resource table read {}: {Each}", At.display()))?;

	match Scanned.as_ref() {
		Ok(Table) => Ok(Table.clone()),

		Err(Why) => Err(anyhow!("{Why}")),
	}
}

use std::path::Path;

use anyhow::{Result, anyhow};

use super::Model::Table;
