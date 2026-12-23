//! # Surface::Path: the single tree path scheme
//!
//! ## Contract
//!
//! - Constants: `Root` (`Configuration`), `SourceRoot`
//!   (`Configuration/Source`), `GeneratedRoot` (`Configuration/Generated`, the
//!   Cocoon/Vine Water root), `WaterGeneratedRoot`
//!   (`Configuration/Generated/Water`), `WaterOverrideRoot`
//!   (`Configuration/Override/Water`) and `RestGeneratedRoot`
//!   (`Configuration/Generated/Rest`).
//! - `SourceFile(<Surface>)`, `GeneratedFile(<Surface>)`,
//!   `OverrideFile(<Surface>)`, `RestFile(<Table>)`,
//!   `ElementGeneratedFile(<Element>, <Surface>)`, `Module(<Surface>)` and
//!   `TileID(<Element>, <Surface>)`: build the manual, Water-generated,
//!   Water-override, Rest-generated, per-Element generated, module and tile-id
//!   spellings.
//! - `FromSource`, `FromGenerated`, `FromOverride`, `FromRest`,
//!   `FromElementGenerated`, `FromFile` and `FromTile`: extract the surface or
//!   table id from a path or tile id and round-trip every builder.
//! - `MUST` keep one spelling of every root, the `.rs` suffix and the
//!   `<Element>/<Surface>` tile prefix.
//! - Refuses paths outside the tree, paths without a `.rs` suffix, empty
//!   surfaces, and `Module`/`Matrix`/`ILanguageFeaturesService` table files in
//!   the Generated, Override and Element-generated trees with `None`
//!   (mechanism: `strip_*`/`match`); `FromTile` refuses an id without the
//!   `<Element>/` prefix or with an empty surface (mechanism:
//!   `strip_prefix`/`then_some`).
//!
//! ## Limits
//!
//! - Does not check filesystem existence or validate surface characters; the
//!   surface grammar lives in `Identity`.
//! - `FromSource` does not refuse index-like names; only the generated trees
//!   refuse the table files.
//! - `FromFile` tries Source, then Generated, then Override; callers needing
//!   Rest or Override-first lookup precedence must call the specific extractor.
//!
//! Because: Water, the build script and ProviderLookup must spell the same
//! paths and tile id, so deriving them here keeps one spelling instead of a
//! literal in each consumer.

/// Root of the Configuration trees, relative to the Element root.
pub const Root:&str = "Configuration";

/// Hand-authored source tree.
pub const SourceRoot:&str = "Configuration/Source";

/// Cocoon/Vine Water-generated tree root.
pub const GeneratedRoot:&str = "Configuration/Generated";

/// Mountain's Water-generated tile tree.
pub const WaterGeneratedRoot:&str = "Configuration/Generated/Water";

/// Mountain's authored override tree.
pub const WaterOverrideRoot:&str = "Configuration/Override/Water";

/// Build-generated Rest table tree.
pub const RestGeneratedRoot:&str = "Configuration/Generated/Rest";

/// The generated root for `Element`: Mountain uses `WaterGeneratedRoot`,
/// Cocoon/Vine use `GeneratedRoot`.
pub fn ElementGeneratedRoot(Element:&str) -> &'static str {
	match Element {
		"Mountain" => WaterGeneratedRoot,

		_ => GeneratedRoot,
	}
}

/// Manual source file for `Surface`: `Configuration/Source/<Surface>.rs`.
pub fn SourceFile(Surface:&str) -> String {
	format!("{SourceRoot}/{Surface}.rs")
}

/// Mountain's generated file for `Surface`:
/// `Configuration/Generated/Water/<Surface>.rs`.
pub fn GeneratedFile(Surface:&str) -> String {
	format!("{WaterGeneratedRoot}/{Surface}.rs")
}

/// Mountain's override file for `Surface`:
/// `Configuration/Override/Water/<Surface>.rs`.
pub fn OverrideFile(Surface:&str) -> String {
	format!("{WaterOverrideRoot}/{Surface}.rs")
}

/// Rest-generated table file: `Configuration/Generated/Rest/<Table>.rs`.
pub fn RestFile(Table:&str) -> String {
	format!("{RestGeneratedRoot}/{Table}.rs")
}

/// Generated file for `Element` under its Water root:
/// `Configuration/Generated/Water/<Surface>.rs` for Mountain and
/// `Configuration/Generated/<Surface>.rs` for Cocoon/Vine.
pub fn ElementGeneratedFile(Element:&str, Surface:&str) -> String {
	format!("{}/{}.rs", ElementGeneratedRoot(Element), Surface)
}

/// Module identifier for `Surface` in a `Module.rs` index: the surface with
/// `/` replaced by `_`.
pub fn Module(Surface:&str) -> String { Surface.replace('/', "_") }

/// Tile id for `Surface` under `Element`: `<Element>/<Surface>`.
pub fn TileID(Element:&str, Surface:&str) -> String {
	format!("{Element}/{Surface}")
}

/// Surface id from a manual source file path.
pub fn FromSource(File:&str) -> Option<&str> {
	FromTree(SourceRoot, File, false)
}

/// Surface id from Mountain's generated file path; refuses the tree's index
/// files.
pub fn FromGenerated(File:&str) -> Option<&str> {
	FromTree(WaterGeneratedRoot, File, true)
}

/// Surface id from Mountain's override file path; refuses the tree's index
/// files.
pub fn FromOverride(File:&str) -> Option<&str> {
	FromTree(WaterOverrideRoot, File, true)
}

/// Table id from a Rest-generated file path.
pub fn FromRest(File:&str) -> Option<&str> {
	FromTree(RestGeneratedRoot, File, false)
}

/// Surface id from `Element`'s generated file path; refuses the tree's index
/// files.
pub fn FromElementGenerated<'a>(Element:&str, File:&'a str) -> Option<&'a str> {
	FromTree(ElementGeneratedRoot(Element), File, true)
}

/// Surface id from a file in the Source, Generated or Override tree.
pub fn FromFile(File:&str) -> Option<&str> {
	FromSource(File)
		.or_else(|| FromGenerated(File))
		.or_else(|| FromOverride(File))
}

/// Surface id from a tile id; `None` unless it starts with `<Element>/`.
pub fn FromTile<'a>(Element:&str, Tile:&'a str) -> Option<&'a str> {
	let Surface = Tile.strip_prefix(Element)?.strip_prefix('/')?;

	(!Surface.is_empty()).then_some(Surface)
}

/// Extracts the surface id under `Prefix`, requiring a `/` separator and `.rs`
/// suffix, and optionally refusing index names.
fn FromTree<'a>(
	Prefix:&str,

	File:&'a str,

	RefuseIndex:bool,
) -> Option<&'a str> {
	let Relative = File.strip_prefix(Prefix)?.strip_prefix('/')?;

	let Surface = Relative.strip_suffix(".rs")?;

	if Surface.is_empty() {
		return None;
	}

	if RefuseIndex
		&& matches!(Surface, "Module" | "Matrix" | "ILanguageFeaturesService")
	{
		return None;
	}

	Some(Surface)
}
