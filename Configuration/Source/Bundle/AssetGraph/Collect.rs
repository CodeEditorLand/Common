//! # Bundle::AssetGraph::Collect: build the graph from a directory or manifest rows
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Hash>) -> Result<Graph>`: walks `Root` in sorted order
//!   through the shared `Hosted::Scan::Files` walker (links not followed, walk
//!   errors refused), adds one node per regular file with its slash-normalised
//!   relative path, kind, bare MIME type, embedded route and byte length,
//!   computes the SHA-256 only when `Hash(relative)` is true through the
//!   stamp-validated `Hosted::Digest::File`/`Hosted::Scan::File::Digest` cache,
//!   sorts by path and folds `Count`, `TotalBytes` and the canonical metadata
//!   `Digest`.
//! - `From_Files(<Files>) -> Graph`: builds the graph from already-hashed
//!   manifest rows (`Path`, `Kind`, `Bytes`, `SHA256`) without re-reading the
//!   bytes; MIME and route are classified from the path.
//! - Refuses a missing or non-directory root, a walk error, a metadata error or
//!   a digest error as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - `Fn` skips symbolic links, directories and special files.
//! - `From_Files` trusts the manifest rows' `Bytes`/`SHA256`; it does not
//!   verify them against disk.

/// Walk `Root` and build the static asset graph.
pub fn Fn(Root: &Path, Hash: fn(&str) -> bool) -> Result<Graph> {
	if !Root.is_dir() {
		bail!("asset graph root is not a directory: {}", Root.display());
	}

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: &[],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: false,

		Refuse_Errors: true,
	};

	let Files = Hosted::Scan::Files::Try(Root, &Options).map_err(|Cause| {
		anyhow!("asset graph walk {}: {Cause}", Root.display())
	})?;

	let mut Nodes: Vec<Node> = Vec::new();

	for Path in Files {
		let Some(Relative) = Hosted::Path::Relative::Fn(Root, &Path) else {
			return Err(anyhow!(
				"asset graph relative {}: path is outside root {}",
				Path.display(),
				Root.display()
			));
		};

		let (Kind, MIME, Route) = super::Classify::Fn(&Relative);

		let SHA256 = if Hash(&Relative) {
			Some(
				Hosted::Digest::File::Fn(&Path)
					.map_err(|Cause| anyhow!("asset graph digest {Cause}"))?,
			)
		} else {
			None
		};

		Nodes.push(Node {
			Path: Relative,

			Kind: Kind.to_string(),

			MIME: MIME.to_string(),

			Route: Route.to_string(),

			Bytes: std::fs::metadata(&Path)
				.map_err(|Cause| {
					anyhow!("asset graph metadata {}: {Cause}", Path.display())
				})?
				.len(),

			SHA256,
		});
	}

	Ok(Graph::Assemble(Nodes))
}

/// Build the graph from already-hashed manifest rows.
pub fn From_Files(
	Files: &[crate::Bundle::Manifest::Model::File::ModelFile],
) -> Graph {
	let Nodes: Vec<Node> = Files
		.iter()
		.map(|Each| {
			let (Kind, MIME, Route) = super::Classify::Fn(&Each.Path);

			Node {
				Path: Each.Path.clone(),

				Kind: Kind.to_string(),

				MIME: MIME.to_string(),

				Route: Route.to_string(),

				Bytes: Each.Bytes,

				SHA256: Some(Each.SHA256.clone()),
			}
		})
		.collect();

	Graph::Assemble(Nodes)
}

use std::path::Path;

use anyhow::{Result, anyhow, bail};

use super::Model::{Graph, Node};
