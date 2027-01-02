//! # Bundle::ResourceTable::Write: write one resource table
//!
//! ## Contract
//!
//! - `Fn(<Path>, &Table) -> Result<()>`: writes the table as pretty JSON with a
//!   trailing newline; when the file already holds those exact bytes the write
//!   is skipped so the file's mtime does not churn on an unchanged build.
//! - The write goes through `Hosted::File::Writes::WriteChanged` (bounded-chunk
//!   compare, then atomic replace), so a reader never observes a half-written
//!   table, an unchanged file is not rewritten, and a failed write removes its
//!   temporary.
//! - Refuses a serialise or write failure as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - It does not create the parent directory itself (the atomic writer does).

/// Write one resource table as pretty JSON, only when its bytes changed.
pub fn Fn(At: &Path, Table: &Table) -> Result<()> {
	let Text = serde_json::to_string_pretty(Table)
		.map_err(|Each| anyhow!("resource table serialise: {Each}"))?;

	let Text = format!("{Text}\n");

	Hosted::File::Writes::WriteChanged::Fn(At, &Text)
		.map(|_| ())
		.map_err(|Each| anyhow!("resource table write: {Each}"))
}

use std::path::Path;

use anyhow::{Result, anyhow};

use super::Model::Table;
