//! # Common::Boundary::Rule::FacadeRoots: crate roots that mark a cross-plane pub use facade

/// Workspace crate roots that mark a `pub use` line as a cross-plane facade.
///
/// Local barrel modules that share a crate name (`Cache`, `Compile`,
/// `Derive`, `Exchange`, `Fact`, `Factory`, `Grove`, `Identity`, `Kernel`,
/// `Reactor`, `Rest`, `Runtime`, `Vine`) are intentionally absent; a leading
/// `::` still marks those roots as external.
pub const Const:[&str; 43] = [
	"Air",

	"Codegen",

	"Common",

	"Composite",

	"Compositional",

	"Connective",

	"Console",

	"Constructive",

	"Echo",

	"Eliminate",

	"Evidential",

	"FeatureCore",

	"Generator",

	"Grammar",

	"Hosted",

	"Implementation",

	"Intake",

	"Knowledge",

	"Lexeme",

	"Lexical",

	"LibraryAir",

	"LibraryGrove",

	"LibraryMaintain",

	"LibraryMountain",

	"LibraryRest",

	"LibrarySideCar",

	"LibraryStore",

	"Lower",

	"Maintain",

	"Mist",

	"Mountain",

	"Operational",

	"Projective",

	"Pulse",

	"Rail",

	"Reactive",

	"SideCar",

	"Spatial",

	"Store",

	"Style",

	"Syntactic",

	"Tabular",

	"TestSupport",
];
