//! # Common::Boundary: the product-plane boundary gate every product Element shares
//!
//! ## Contract
//!
//! - `FORBIDDEN_TOKENS`: research/driver artifacts the product plane must never
//!   reference (`Keys.json`, `Keys.rs`, `Research/`, `Policy.json`,
//!   `Schema.json`, `Dictionary.json`, `Protocol.json`, `Shortcuts.json`).
//! - `TOKEN_EXCEPTIONS` / `Token_Allowed(File, Token)`: product-owned writers
//!   that legitimately name one forbidden artifact: Rest's
//!   `Configuration/Source/Schema.rs` owns the schema model and writes
//!   `Schema.json` when Water calls it. The writer is allowed; product reads of
//!   Water's ledger stay forbidden.
//! - `FORBIDDEN_DEPS`: research/driver crates a product Element must never
//!   depend on (`Water`, `Schema`, `Policy`, `Extension`, `Harness`, `Oracle`,
//!   `Shock`, `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`, `Script`,
//!   `Compile`, `Keys`, `Research`, `Driver`).
//! - `Scan_Text(Text) -> Vec<(usize, &'static str)>`: line-numbered forbidden
//!   token hits in code lines; `//` comments are not facts.
//! - `Deps_Of(Manifest) -> Vec<String>`: forbidden dependency names declared
//!   under `[dependencies]`, `[build-dependencies]` or `[dev-dependencies]`,
//!   including target-specific tables, subtables and dotted keys.
//! - `Facades_Of(Text) -> Vec<(usize, String)>`: `pub use` facade lines found
//!   in product source.
//! - `Report(Root) -> Result<Summary, String>`: scans `Configuration/Source`
//!   and `Configuration/Build.rs` for forbidden references, `Keys`/`Research`
//!   files, forbidden dependencies, local classification ledgers
//!   (`Configuration/Classification.json`, `Configuration/RouteState.json`),
//!   `pub use` facades, the silent-null scan (`Store::Discard::Scan_Source`),
//!   and requires `README.md` to declare the Product plane.
//! - `Report_With(Root, Silent_Scan) -> Result<Summary, String>`: the same
//!   report with the silent-null scan optional (an Element without a `Store`
//!   dependency passes `false`).
//! - `Summary::Passed`: no forbidden references, files, dependencies, local
//!   ledgers or facades, `Silent == 0` and `Plane_Declared`.
//! - `Check(Root) -> Result<String, String>`: hard gate.
//! - `Check_Named(Root, Name, Silent_Scan) -> Result<String, String>`: hard
//!   gate refusing as `<Name>_boundary refused: <detail>`.
//! - `Boundary_Tests!(<Crate>)`: expands the shared boundary test functions in
//!   an Element's `Test/Boundary.rs`.
//! - `Boundary_Helper_Tests!(<Crate>)`: expands the shared helper tests
//!   (`Scan_Text`, `Deps_Of`, `Facades_Of`) for a variant gate whose `Report`
//!   signature differs.
//! - `Named_Files(Dir, Names, Out)` and `Rust_Files(Dir, Out)`: recursive file
//!   collectors shared by the Element boundary gates; `Rust_Files` appends in
//!   sorted path order and `Named_Files` reports `/`-normalised paths so a
//!   report row is identical on every OS.
//! - `MUST NOT` read a source key to decide.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Does not read a generated tree; Water ledgers stay with the caller.
//! - `Scan_Source` counts exact null-return forms only.
//!
//! Because: every product Element carried its own copy of this gate; one owner
//! keeps the forbidden lists and report format from drifting apart.

use std::path::{Path, PathBuf};

/// Research/driver artifacts the product plane must never reference.
pub const FORBIDDEN_TOKENS:[&str; 8] = [
	"Keys.json",
	"Keys.rs",
	"Research/",
	"Policy.json",
	"Schema.json",
	"Dictionary.json",
	"Protocol.json",
	"Shortcuts.json",
];

/// Product-owned writers that legitimately name one forbidden artifact.
///
/// `Rest`'s schema parser (`Configuration/Source/Schema.rs`) owns the VS Code
/// schema model and writes `Schema.json` when Water calls it. Only that
/// `(file, token)` pair is exempt; every other reference stays forbidden.
pub const TOKEN_EXCEPTIONS:[(&str, &str); 1] = [
	("Configuration/Source/Schema.rs", "Schema.json"),
];

/// Whether `File` (root-relative, `/`-separated) may name `Token` because it is
/// the product-owned writer of that artifact.
pub fn Token_Allowed(File:&str, Token:&str) -> bool {
	TOKEN_EXCEPTIONS
		.iter()
		.any(|(Allowed_File, Allowed_Token)| {
			*Allowed_File == File && *Allowed_Token == Token
		})
}

/// Research/driver crates the product build must never depend on.
pub const FORBIDDEN_DEPS:[&str; 17] = [
	"Water",
	"Schema",
	"Policy",
	"Extension",
	"Harness",
	"Oracle",
	"Shock",
	"Coverage",
	"Parity",
	"Reverse",
	"Flow",
	"Addon",
	"Script",
	"Compile",
	"Keys",
	"Research",
	"Driver",
];

/// Product-plane boundary report.
#[derive(Clone, Debug, Default)]
pub struct Summary {
	/// Product source files scanned.
	pub Files_Scanned:usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs:Vec<String>,

	/// `Keys`/`Research` files found under `Configuration` or `Source`.
	pub Research_Files:Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Research_Deps:Vec<String>,

	/// Local classification ledgers that must live in Water instead.
	pub Local_Ledgers:Vec<String>,

	/// `pub use` facade lines under `Configuration/Source` (must be none).
	pub Facades:Vec<String>,

	/// Silent-null scan count over `Configuration/Source`.
	pub Silent:usize,

	/// Whether `README.md` declares the Product plane.
	pub Plane_Declared:bool,
}

impl Summary {
	/// Whether every product-plane boundary condition holds.
	pub fn Passed(&self) -> bool {
		Passed_Base(
			&self.Forbidden_Refs,
			&self.Research_Files,
			&self.Research_Deps,
			&self.Local_Ledgers,
			&self.Facades,
			self.Silent,
			self.Plane_Declared,
		)
	}

	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"{}; silent {}; plane {}",
			Detail_Prefix(
				self.Files_Scanned,
				self.Forbidden_Refs.len(),
				self.Research_Files.len(),
				self.Research_Deps.len(),
				self.Local_Ledgers.len(),
				self.Facades.len(),
			),
			self.Silent,
			self.Plane_Declared,
		)
	}
}

/// Whether the shared boundary conditions hold: no forbidden refs/files/deps,
/// no local ledgers or facades, `Silent == 0` and the plane declared.
pub fn Passed_Base(
	Forbidden_Refs:&[String],

	Research_Files:&[String],

	Research_Deps:&[String],

	Local_Ledgers:&[String],

	Facades:&[String],

	Silent:usize,

	Plane_Declared:bool,
) -> bool {
	Forbidden_Refs.is_empty()
		&& Research_Files.is_empty()
		&& Research_Deps.is_empty()
		&& Local_Ledgers.is_empty()
		&& Facades.is_empty()
		&& Silent == 0
		&& Plane_Declared
}

/// The shared detail prefix: files, forbidden refs/files/deps, ledgers and
/// facades counts.
pub fn Detail_Prefix(
	Files_Scanned:usize,

	Forbidden_Refs:usize,

	Research_Files:usize,

	Research_Deps:usize,

	Local_Ledgers:usize,

	Facades:usize,
) -> String {
	format!(
		"files {} scanned; forbidden refs {} files {} deps {}; local ledgers {} \
		 facades {}",
		Files_Scanned,
		Forbidden_Refs,
		Research_Files,
		Research_Deps,
		Local_Ledgers,
		Facades,
	)
}

/// Returns the code part of `Line`: everything before the first `//` that is
/// outside a string or char literal.
fn Code_Of(Line:&str) -> &str {
	let Bytes = Line.as_bytes();

	let mut Index = 0usize;

	let mut InString = false;

	let mut Escape = false;

	while Index < Bytes.len() {
		let Byte = Bytes[Index];

		if InString {
			if Escape {
				Escape = false;
			} else if Byte == b'\\' {
				Escape = true;
			} else if Byte == b'"' {
				InString = false;
			}

			Index += 1;

			continue;
		}

		if Byte == b'"' {
			InString = true;

			Index += 1;

			continue;
		}

		if Byte == b'\'' {
			let Skip = match Bytes.get(Index + 1) {
				Some(&b'\\') => {
					let mut End = Index + 2;

					while End < Bytes.len() && Bytes[End] != b'\'' {
						End += 1;
					}

					if End < Bytes.len() { End - Index + 1 } else { 0 }
				},

				Some(_) if Bytes.get(Index + 2) == Some(&b'\'') => 3,

				_ => 0,
			};

			if Skip > 0 {
				Index += Skip;

				continue;
			}
		}

		if Byte == b'/' && Bytes.get(Index + 1) == Some(&b'/') {
			return &Line[..Index];
		}

		Index += 1;
	}

	Line
}

/// Line-numbered hits of a forbidden token in code lines.
///
/// `//` comments are not facts and are skipped, except inside string and char
/// literals where `//` is ordinary code.
pub fn Scan_Text(Text:&str) -> Vec<(usize, &'static str)> {
	let mut Out = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		if Line.trim_start().starts_with("//") {
			continue;
		}

		let Code = Code_Of(Line);

		for Token in FORBIDDEN_TOKENS {
			if Code.contains(Token) {
				Out.push((Index + 1, Token));
			}
		}
	}

	Out
}

/// Whether `Section` is one of Cargo's dependency table headers, including a
/// target-specific variant such as `[target.'cfg(unix)'.dependencies]`.
fn Dependency_Section(Section:&str) -> bool {
	Section == "[dependencies]"
		|| Section == "[build-dependencies]"
		|| Section == "[dev-dependencies]"
		|| Section.ends_with(".dependencies]")
		|| Section.ends_with(".build-dependencies]")
		|| Section.ends_with(".dev-dependencies]")
}

/// Whether `Parent` is a dependency table header without brackets.
fn Dependency_Parent(Parent:&str) -> bool {
	Parent == "dependencies"
		|| Parent == "build-dependencies"
		|| Parent == "dev-dependencies"
		|| Parent.ends_with(".dependencies")
		|| Parent.ends_with(".build-dependencies")
		|| Parent.ends_with(".dev-dependencies")
}

/// Forbidden dependency names declared in a Cargo manifest.
///
/// Covers the three dependency tables, target-specific variants, subtable
/// declarations (`[dependencies.Water]`) and dotted keys
/// (`Water.workspace = true`).
pub fn Deps_Of(Manifest:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Section = String::new();

	for Line in Manifest.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with('[') && Trimmed.ends_with(']') {
			if let Some(Header) = Trimmed
				.strip_prefix('[')
				.and_then(|Item| Item.strip_suffix(']'))
			{
				if let Some((Parent, Name)) = Header.rsplit_once('.') {
					if FORBIDDEN_DEPS.contains(&Name)
						&& Dependency_Parent(Parent)
					{
						Out.push(format!("{}:{}", Trimmed, Name));
					}
				}
			}

			Section = Trimmed.to_string();

			continue;
		}

		if !Dependency_Section(&Section) {
			continue;
		}

		let Name = Trimmed
			.split('=')
			.next()
			.unwrap_or("")
			.trim()
			.split('.')
			.next()
			.unwrap_or("")
			.trim();

		if FORBIDDEN_DEPS.contains(&Name) {
			Out.push(format!("{}:{}", Section, Name));
		}
	}

	Out
}

/// `pub use` facade lines found in product source, line-numbered.
pub fn Facades_Of(Text:&str) -> Vec<(usize, String)> {
	let mut Out:Vec<(usize, String)> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim_start();

		if Trimmed.starts_with("pub use ") {
			Out.push((Index + 1, Trimmed.to_string()));
		}
	}

	Out
}

/// Normalises path separators to `/` so report rows are identical on every OS.
fn Slash(Text:&str) -> String { Text.replace('\\', "/") }

/// Collects every `*.rs` under `Dir`, sorted.
pub fn Rust_Files(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	let mut Paths:Vec<PathBuf> =
		Entries.flatten().map(|Entry| Entry.path()).collect();

	Paths.sort();

	let mut Found:Vec<PathBuf> = Vec::new();

	for Path in Paths {
		if Path.is_dir() {
			Rust_Files(&Path, &mut Found);
		} else if Path.extension().and_then(|Item| Item.to_str()) == Some("rs")
		{
			Found.push(Path);
		}
	}

	Found.sort();

	Out.extend(Found);
}

/// Collects files under `Dir` whose file name is one of `Names`.
pub fn Named_Files(Dir:&Path, Names:&[&str], Out:&mut Vec<String>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Named_Files(&Path, Names, Out);

			continue;
		}

		if Names.contains(
			&Path
				.file_name()
				.and_then(|Item| Item.to_str())
				.unwrap_or("")
				.to_string()
				.as_str(),
		) {
			Out.push(Slash(&Path.to_string_lossy()));
		}
	}
}

/// Builds the boundary report for `Root`, running the silent-null scan.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` or `README.md` is unreadable or a source
/// file cannot be read or scanned.
pub fn Report(Root:&Path) -> Result<Summary, String> { Report_With(Root, true) }

/// Builds the boundary report for `Root`; `Silent_Scan` runs the
/// `Store::Discard::Scan_Source` scan when true.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` or `README.md` is unreadable or a source
/// file cannot be read or scanned.
pub fn Report_With(Root:&Path, Silent_Scan:bool) -> Result<Summary, String> {
	let Configuration = Root.join("Configuration");

	let mut Summary = Summary::default();

	let mut Files:Vec<PathBuf> = Vec::new();

	Rust_Files(&Configuration.join("Source"), &mut Files);

	let Build = Configuration.join("Build.rs");

	if Build.is_file() {
		Files.push(Build);
	}

	Files.sort();

	let Own =
		std::fs::canonicalize(Configuration.join("Source").join("Boundary.rs"))
			.ok();

	for Path in Files.iter() {
		if std::fs::canonicalize(Path)
			.ok()
			.is_some_and(|Item| Some(&Item) == Own.as_ref())
		{
			continue;
		}

		let Text = std::fs::read_to_string(Path).map_err(|Error| {
			format!("boundary: {}: {Error}", Path.display())
		})?;

		Summary.Files_Scanned += 1;

		let Relative = Slash(
			&Path.strip_prefix(Root).unwrap_or(Path).to_string_lossy(),
		);

		for (Line, Token) in Scan_Text(&Text) {
			if Token_Allowed(&Relative, Token) {
				continue;
			}

			Summary.Forbidden_Refs.push(format!(
				"{}:{}: {}",
				Relative,
				Line,
				Token
			));
		}

		if Path
			.strip_prefix(&Configuration)
			.ok()
			.and_then(|Rest| Rest.to_str())
			.is_some_and(|Rest| Rest.starts_with("Source"))
		{
			for (Line, Text) in Facades_Of(&Text) {
				Summary
					.Facades
					.push(format!("{}:{}: {}", Relative, Line, Text));
			}
		}

		if Silent_Scan {
			Summary.Silent += Store::Discard::Scan_Source(&Text)
				.map_err(|Error| {
					format!("boundary: {}: {Error}", Path.display())
				})?
				.Silent;
		}
	}

	let mut Research:Vec<String> = Vec::new();

	Named_Files(&Configuration, &["Keys.json", "Keys.rs"], &mut Research);

	Named_Files(&Root.join("Source"), &["Keys.json", "Keys.rs"], &mut Research);

	Research.sort();

	Research.dedup();

	Summary.Research_Files = Research;

	Summary.Research_Deps = Deps_Of(
		&std::fs::read_to_string(Root.join("Cargo.toml"))
			.map_err(|Error| format!("boundary: Cargo.toml: {Error}"))?,
	);

	for Name in ["Classification.json", "RouteState.json"] {
		if Configuration.join(Name).is_file() {
			Summary.Local_Ledgers.push(Name.to_string());
		}
	}

	Summary.Plane_Declared = std::fs::read_to_string(Root.join("README.md"))
		.map_err(|Error| format!("boundary: README.md: {Error}"))?
		.contains("Product plane");

	Ok(Summary)
}

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
///
/// # Errors
///
/// Returns the `Report` error or the refusal detail with every count.
pub fn Check(Root:&Path) -> Result<String, String> {
	Check_Named(Root, "common", true)
}

/// Hard boundary gate refusing as `<Name>_boundary refused: <detail>`;
/// `Silent_Scan` runs the silent-null scan when true.
///
/// # Errors
///
/// Returns the `Report_With` error or the refusal detail with every count.
pub fn Check_Named(
	Root:&Path,

	Name:&str,

	Silent_Scan:bool,
) -> Result<String, String> {
	let Summary = Report_With(Root, Silent_Scan)?;

	if Summary.Passed() {
		Ok(Summary.Detail())
	} else {
		Err(format!("{Name}_boundary refused: {}", Summary.Detail()))
	}
}

/// Generates the shared product-plane boundary gate tests for one Element.
///
/// Invoke from the Element's `Test/Boundary.rs` as
/// `Common::Boundary_Tests!(<Crate>);`.
#[macro_export]
macro_rules! Boundary_Tests {

	($Crate:ident) => {
		#[test]
		fn Scan_Text_Ignores_Comments_And_Names_Code_Hits() {
			let Text = "// Policy.json in a comment\nlet a = \"Schema.json\";\nlet b = load(\"Keys.json\");\nlet c = \"Protocol.json\";\n";

			assert_eq!(
				$Crate::Boundary::Scan_Text(Text),

				vec![(2, "Schema.json"), (3, "Keys.json"), (4, "Protocol.json"),]
			);
		}

		#[test]
		fn Scan_Text_Keeps_Code_After_A_Comment_Marker_In_A_String() {
			let Text = "let url = \"https://example.test/\"; let key = \"Keys.json\";\nlet path = \"Policy.json\"; // Policy.json in a comment\nlet quote = '\"'; let schema = \"Schema.json\";\n";

			assert_eq!(
				$Crate::Boundary::Scan_Text(Text),

				vec![(1, "Keys.json"), (2, "Policy.json"), (3, "Schema.json"),]
			);
		}

		#[test]
		fn Deps_Of_Reports_Only_Forbidden_Product_Dependencies() {
			let Manifest = concat!(
				"[package]\nname = \"",

				stringify!($Crate),

				"\"\n\n[dependencies]\nCommon = { workspace = true }\nWater = { workspace = true }\n\n[build-dependencies]\nConnective = { workspace = true }\n\n[dev-dependencies]\nSchema = { workspace = true }\n"
			);

			assert_eq!(
				$Crate::Boundary::Deps_Of(Manifest),

				vec![
					"[dependencies]:Water".to_string(),

					"[dev-dependencies]:Schema".to_string(),
				]
			);
		}

		#[test]
		fn Deps_Of_Reports_Subtables_Dotted_Keys_And_Target_Sections() {
			let Manifest = concat!(
				"[package]\nname = \"",

				stringify!($Crate),

				"\"\n\n[dependencies]\nStore = { workspace = true }\nWater.workspace = true\n\n[dependencies.Schema]\nversion = \"1\"\n\n[target.'cfg(unix)'.dev-dependencies]\nPolicy = { workspace = true }\n\n[dev-dependencies.Oracle]\npath = \"../Oracle\"\n"
			);

			assert_eq!(
				$Crate::Boundary::Deps_Of(Manifest),

				vec![
					"[dependencies]:Water".to_string(),

					"[dependencies.Schema]:Schema".to_string(),

					"[target.'cfg(unix)'.dev-dependencies]:Policy".to_string(),

					"[dev-dependencies.Oracle]:Oracle".to_string(),
				]
			);
		}

		#[test]
		fn Facades_Of_Reports_Pub_Use_Lines() {
			let Text = "pub use crate::X;\n	pub use Other::Y as Z;\nuse crate::Q;\n// pub use in comment\n";

			let Hits = $Crate::Boundary::Facades_Of(Text);

			assert_eq!(Hits.len(), 2, "{Hits:?}");

			assert_eq!(Hits[0].0, 1);

			assert_eq!(Hits[1].0, 2);
		}

		#[test]
		fn Report_Scans_Root_Source_For_Research_Files() {
			let Root = std::env::temp_dir().join(format!(
				concat!(stringify!($Crate), "-Boundary-{}-{}"),

				std::process::id(),

				u128::from(
					std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos()
				)
			));

			std::fs::create_dir_all(Root.join("Configuration/Source"))
				.expect("configuration source dir");

			std::fs::create_dir_all(Root.join("Source"))
				.expect("root source dir");

			std::fs::write(
				Root.join("Cargo.toml"),

				concat!(
					"[package]\nname = \"",

					stringify!($Crate),

					"\"\nversion = \"0.0.1\"\n"
				),
			)
			.expect("manifest");

			std::fs::write(Root.join("README.md"), "Product plane\n")
				.expect("readme");

			std::fs::write(
				Root.join("Configuration/Source/Library.rs"),

				"pub fn Fn() {}\n",
			)
			.expect("library source");

			std::fs::write(
				Root.join("Source/Keys.rs"),

				"pub const K:&str = \"\";\n",
			)
			.expect("keys");

			let Summary = $Crate::Boundary::Report(&Root).expect("report");

			assert_eq!(Summary.Files_Scanned, 1);

			assert!(
				Summary
					.Research_Files
					.iter()
					.any(|Item| Item.ends_with("Source/Keys.rs")),

				"{:?}",

				Summary.Research_Files
			);

			assert!(!Summary.Passed(), "research files fail the gate");

			assert!($Crate::Boundary::Check(&Root).is_err());

			std::fs::remove_dir_all(&Root)
				.expect("temporary tree is removed");
		}

		#[test]
		fn Current_Tree_Reports_Boundary_State() {
			let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

			let Summary = $Crate::Boundary::Report(Root).expect("report");

			assert!(Summary.Files_Scanned > 10, "{}", Summary.Detail());

			assert!(
				Summary.Forbidden_Refs.is_empty(),

				"{:?}",

				Summary.Forbidden_Refs
			);

			assert!(
				Summary.Research_Files.is_empty(),

				"{:?}",

				Summary.Research_Files
			);

			assert!(
				Summary.Research_Deps.is_empty(),

				"{:?}",

				Summary.Research_Deps
			);

			assert!(
				Summary.Local_Ledgers.is_empty(),

				"{:?}",

				Summary.Local_Ledgers
			);

			assert!(Summary.Facades.is_empty(), "{:?}", Summary.Facades);

			assert_eq!(Summary.Silent, 0, "silent nulls");

			assert!(
				Summary.Plane_Declared,

				"README must declare the Product plane"
			);

			assert!(Summary.Passed(), "{}", Summary.Detail());

			let Detail =
				$Crate::Boundary::Check(Root).expect("boundary gate passes");

			assert!(
				Detail.contains("forbidden refs 0 files 0 deps 0"),

				"{Detail}"
			);

			assert!(Detail.contains("facades 0"), "{Detail}");

			assert!(Detail.contains("silent 0"), "{Detail}");

			assert!(Detail.contains("plane true"), "{Detail}");
		}
	};
}

/// Generates the shared helper tests for a boundary gate variant whose
/// `Report` signature differs from the standard one.
#[macro_export]
macro_rules! Boundary_Helper_Tests {

	($Crate:ident) => {
		#[test]
		fn Scan_Text_Ignores_Comments_And_Names_Code_Hits() {
			let Text = "// Policy.json in a comment\nlet a = \"Schema.json\";\nlet b = load(\"Keys.json\");\nlet c = \"Protocol.json\";\n";

			assert_eq!(
				$Crate::Boundary::Scan_Text(Text),

				vec![(2, "Schema.json"), (3, "Keys.json"), (4, "Protocol.json"),]
			);
		}

		#[test]
		fn Deps_Of_Reports_Only_Forbidden_Product_Dependencies() {
			let Manifest = concat!(
				"[package]\nname = \"",

				stringify!($Crate),

				"\"\n\n[dependencies]\nCommon = { workspace = true }\nWater = { workspace = true }\n\n[build-dependencies]\nConnective = { workspace = true }\n\n[dev-dependencies]\nSchema = { workspace = true }\n"
			);

			assert_eq!(
				$Crate::Boundary::Deps_Of(Manifest),

				vec![
					"[dependencies]:Water".to_string(),

					"[dev-dependencies]:Schema".to_string(),
				]
			);
		}

		#[test]
		fn Facades_Of_Reports_Pub_Use_Lines() {
			let Text = "pub use crate::X;\n	pub use Other::Y as Z;\nuse crate::Q;\n// pub use in comment\n";

			let Hits = $Crate::Boundary::Facades_Of(Text);

			assert_eq!(Hits.len(), 2, "{Hits:?}");

			assert_eq!(Hits[0].0, 1);

			assert_eq!(Hits[1].0, 2);
		}
	};
}
