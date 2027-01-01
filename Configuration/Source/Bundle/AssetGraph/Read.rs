//! # Bundle::AssetGraph::Read: read and validate one asset graph
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Graph>`: reads, parses and validates one graph
//!   document through `Validate::Fn`; refuses an unreadable, malformed or
//!   invalid document as `Err` (mechanism: `anyhow`). The parsed graph is
//!   cached by file stamp through `Hosted::Scan::File::Parsed` (persistent
//!   shared scan cache when a workspace root is bound or resolvable).
//!
//! ## Limits
//!
//! - It validates the document only; it does not check that the files it names
//!   exist.

/// Read and validate one asset graph document.
pub fn Fn(At: &Path) -> Result<Graph> {
	Hosted::Scan::Cache::Ensure_Bound(At);

	let Scanned = Hosted::Scan::File::Parsed::<Result<Graph, String>>(
		"common-asset-graph",
		At,
		|Text| {
			let Parsed: Graph = serde_json::from_str(Text).map_err(|Each| {
				anyhow!("asset graph parse {}: {Each}", At.display())
					.to_string()
			})?;

			super::Validate::Fn(&Parsed, &[])
				.map_err(|Each| Each.to_string())?;

			Ok(Parsed)
		},
	)
	.map_err(|Each| anyhow!("asset graph read {}: {Each}", At.display()))?;

	match Scanned.as_ref() {
		Ok(Graph) => Ok(Graph.clone()),

		Err(Why) => Err(anyhow!("{Why}")),
	}
}

use std::path::Path;

use anyhow::{Result, anyhow};

use super::Model::Graph;
