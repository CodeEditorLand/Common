//! # Bundle::AssetGraph::Tests: behavior tests for the static asset graph: classification, selective collection, validation and round-trip
//!
//! Behavior tests for the static asset graph: classification invariants and
//! fallback, selective collection, validation negative controls, unreferenced
//! detection and write/read idempotent round-trip.

/// A unique scratch directory for one test.
fn Scratch(Name: &str) -> std::path::PathBuf {
	let Path = std::env::temp_dir()
		.join(format!("land-asset-graph-{}-{Name}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(&Path).expect("create scratch");

	Path
}

/// Write one relative file under `Root`, creating parents.
fn Put(Root: &std::path::Path, Relative: &str, Bytes: &[u8]) {
	let At = Root.join(Relative);

	std::fs::create_dir_all(At.parent().expect("parent")).expect("mkdir");

	std::fs::write(&At, Bytes).expect("write");
}

/// Classification is total and typed: every path yields a non-empty kind,
/// a bare media type and a route that is either the kind or one of the
/// declared special routes; unknown extensions take the asset fallback.
#[test]
fn classify_is_total_and_falls_back_to_asset() {
	for Path in [
		"Static/Application/vs/loader.js",
		"Static/Application/vs/workbench/workbench.desktop.main.css",
		"_astro/app.js.map",
		"Static/Application/vs/nls.js",
		"Static/Application/product.json",
		"Static/Application/vs/workbench/contrib/terminal/browser/media/xterm.worker.js",
		"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.ttf",
		"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.woff2",
		"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.svg",
		"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.wasm",
		"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.unknown",
		"index.html",
	] {
		let (Kind, MIME, Route) = Classify::Fn(Path);

		assert!(!Kind.is_empty(), "{Path} has a kind");

		assert!(
			!MIME.is_empty() && MIME.contains('/'),
			"{Path} has a bare MIME"
		);

		assert!(
			Route == Kind
				|| matches!(
					Route,
					"css-shim" | "no-content" | "nls" | "product"
				),
			"{Path} route {Route} must be the kind or a declared special route"
		);
	}

	let (Map_Kind, Map_MIME, Map_Route) = Classify::Fn("_astro/app.js.map");

	assert_eq!(Map_Kind, "sourcemap");

	assert_eq!(Map_MIME, "application/json");

	assert_eq!(Map_Route, "no-content");

	let (Css_Kind, Css_MIME, Css_Route) = Classify::Fn(
		"Static/Application/vs/workbench/workbench.desktop.main.css",
	);

	assert_eq!(Css_Kind, "style");

	assert_eq!(Css_MIME, "text/css");

	assert_eq!(Css_Route, "css-shim");

	let (Worker_Kind, _, Worker_Route) = Classify::Fn(
		"Static/Application/vs/workbench/contrib/terminal/browser/media/xterm.worker.js",
	);

	assert_eq!(Worker_Kind, "worker");

	assert_eq!(Worker_Route, "worker");

	assert_eq!(
		Classify::Fn(
			"Static/Application/vs/base/browser/ui/codicons/codicon/codicon.unknown"
		),
		("asset", "application/octet-stream", "asset")
	);
}

/// Collection hashes only the paths the predicate selects and sorts nodes.
#[test]
fn collect_hashes_selectively_and_sorts() {
	let Root = Scratch("collect");

	Put(&Root, "index.html", b"<!doctype html>");

	Put(&Root, "Static/Application/vs/loader.js", b"export {};");

	Put(&Root, "Static/Application/vs/app.css", b"body{}");

	let Graph = Collect::Fn(&Root, |Relative: &str| Relative == "index.html")
		.expect("collect");

	assert_eq!(Graph.Schema, "land.rest.asset-graph.v1");

	assert_eq!(Graph.Count, 3);

	assert_eq!(
		Graph.TotalBytes,
		(b"<!doctype html>".len() + b"export {};".len() + b"body{}".len())
			as u64
	);

	assert_eq!(Graph.Nodes[0].Path, "Static/Application/vs/app.css");

	assert_eq!(Graph.Nodes[1].Path, "Static/Application/vs/loader.js");

	assert_eq!(Graph.Nodes[2].Path, "index.html");

	assert_eq!(
		Graph.Nodes[0].Route, "css-shim",
		"workbench CSS takes the shim route"
	);

	assert_eq!(Graph.Nodes[0].SHA256, None);

	assert_eq!(Graph.Nodes[2].SHA256.as_deref().map(str::len), Some(64));

	Validate::Fn(&Graph, &["index.html"]).expect("valid");

	let All = Collect::Fn(&Root, |_| true).expect("collect all");

	assert!(All.Nodes.iter().all(|Node| Node.SHA256.is_some()));

	assert_ne!(All.Digest, Graph.Digest);

	let _ = std::fs::remove_dir_all(&Root);
}

/// A large multi-chunk graph round-trips and an unchanged rewrite is skipped.
#[test]
fn write_large_graph_round_trips_and_skips_unchanged() {
	let Root = Scratch("large-write");

	Put(&Root, "index.html", b"<html></html>");

	let mut Graph = Collect::Fn(&Root, |_| true).expect("collect");

	for Index in 0..1024 {
		Graph.Nodes.push(Node {
			Path: format!("Static/Application/vs/generated/{Index:05}.js"),

			Kind: String::from("script"),

			MIME: String::from("application/javascript"),

			Route: String::from("script"),

			Bytes: Index as u64,

			SHA256: Some("a".repeat(64)),
		});
	}

	Graph.Count = Graph.Nodes.len();

	Graph.TotalBytes = Graph.Nodes.iter().map(|Each| Each.Bytes).sum();

	Graph.Digest = super::Digest::Fn(&Graph.Nodes);

	let At = Root.join("asset-graph-large.json");

	Write::Fn(&At, &Graph).expect("write large");

	let Serialized = std::fs::metadata(&At).expect("stat").len();

	assert!(
		Serialized > 64 * 1024,
		"expected a multi-chunk graph, got {Serialized} bytes"
	);

	let First = std::fs::metadata(&At).expect("stat").modified().ok();

	Write::Fn(&At, &Graph).expect("rewrite unchanged large");

	let Second = std::fs::metadata(&At).expect("stat").modified().ok();

	assert_eq!(First, Second, "unchanged large graph must not rewrite");

	assert_eq!(Read::Fn(&At).expect("read large"), Graph);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Missing required paths and duplicate case-folded paths are refused.
#[test]
fn validate_refuses_missing_and_duplicate() {
	let Root = Scratch("validate");

	Put(&Root, "index.html", b"x");

	let Graph = Collect::Fn(&Root, |_| true).expect("collect");

	Validate::Fn(&Graph, &["index.html"]).expect("present");

	assert!(
		Validate::Fn(&Graph, &["Worker.js"]).is_err(),
		"missing required asset must fail"
	);

	let mut Duplicate = Graph.clone();

	Duplicate.Nodes.push(Node {
		Path: String::from("INDEX.HTML"),

		Kind: String::from("document"),

		MIME: String::from("text/html"),

		Route: String::from("document"),

		Bytes: 1,

		SHA256: None,
	});

	Duplicate.Count = Duplicate.Nodes.len();

	Duplicate.TotalBytes = 2;

	Duplicate.Digest = super::Digest::Fn(&Duplicate.Nodes);

	assert!(
		Validate::Fn(&Duplicate, &[]).is_err(),
		"case-folded duplicate path must fail"
	);

	let mut Tampered = Graph.clone();

	Tampered.TotalBytes += 1;

	assert!(Validate::Fn(&Tampered, &[]).is_err(), "tampered total must fail");

	let _ = std::fs::remove_dir_all(&Root);
}

/// Unreferenced names the nodes the expected set does not contain.
#[test]
fn unreferenced_lists_stale_nodes() {
	let Root = Scratch("unreferenced");

	Put(&Root, "index.html", b"x");

	Put(&Root, "Static/Application/vs/stale.js", b"y");

	let Graph = Collect::Fn(&Root, |_| false).expect("collect");

	let Expected: BBTreeSet<String> =
		["index.html".to_string()].into_iter().collect();

	assert_eq!(
		Validate::Unreferenced(&Graph, &Expected),
		vec![String::from("Static/Application/vs/stale.js")]
	);

	let _ = std::fs::remove_dir_all(&Root);
}

/// Write is idempotent and Read round-trips the validated graph.
#[test]
fn write_and_read_round_trip() {
	let Root = Scratch("roundtrip");

	Put(&Root, "index.html", b"<html></html>");

	let Graph = Collect::Fn(&Root, |_| true).expect("collect");

	let At = Root.join("asset-graph.json");

	Write::Fn(&At, &Graph).expect("write");

	let First = std::fs::metadata(&At).expect("stat").modified().ok();

	Write::Fn(&At, &Graph).expect("rewrite unchanged");

	let Second = std::fs::metadata(&At).expect("stat").modified().ok();

	assert_eq!(First, Second, "unchanged graph must not rewrite the file");

	assert_eq!(Read::Fn(&At).expect("read"), Graph);

	let _ = std::fs::remove_dir_all(&Root);
}

use bbtree::unsync::BBTreeSet;

use super::{Classify, Collect, Model::Node, Read, Validate, Write};
