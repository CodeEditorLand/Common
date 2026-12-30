//! # Common::Boundary::Tests: the shared `Boundary_Tests!` macro
//!
//! ## Contract
//!
//! - `Boundary_Tests!(<Crate>)`: expands the shared boundary test functions in
//!   an Element's `Test/Boundary.rs`, using
//!   `$Crate::Boundary::{Scan::Scan_Text::Fn, Scan::Deps_Of::Fn,
//!   Scan::Facades_Of::Fn, Report::Fn, Check::Fn}`.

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
				$Crate::Boundary::Scan::Scan_Text::Fn(Text),

				vec![(2, "Schema.json"), (3, "Keys.json"), (4, "Protocol.json"),]
			);
		}

		#[test]
		fn Scan_Text_Keeps_Code_After_A_Comment_Marker_In_A_String() {
			let Text = "let url = \"https://example.test/\"; let key = \"Keys.json\";\nlet path = \"Policy.json\"; // Policy.json in a comment\nlet quote = '\"'; let schema = \"Schema.json\";\n";

			assert_eq!(
				$Crate::Boundary::Scan::Scan_Text::Fn(Text),

				vec![(1, "Keys.json"), (2, "Policy.json"), (3, "Schema.json"),]
			);
		}

		#[test]
		fn Scan_Text_Matches_Whole_Filename_Tokens() {
			let Text = "let a = \"../Generated/Fact/Keys.rs\";\nlet b = \"StorageKeys.rs\";\nlet c = \"DebugOnceKeys.rs\";\nlet d = \"Keys.rs\";\nlet e = \"Research/Keys.json\";\n";

			assert_eq!(
				$Crate::Boundary::Scan::Scan_Text::Fn(Text),

				vec![
					(1, "Keys.rs"),

					(4, "Keys.rs"),

					(5, "Keys.json"),

					(5, "Research/"),
				]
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
				$Crate::Boundary::Scan::Deps_Of::Fn(Manifest),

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
				$Crate::Boundary::Scan::Deps_Of::Fn(Manifest),

				vec![
					"[dependencies]:Water".to_string(),

					"[dependencies.Schema]:Schema".to_string(),

					"[target.'cfg(unix)'.dev-dependencies]:Policy".to_string(),

					"[dev-dependencies.Oracle]:Oracle".to_string(),
				]
			);
		}

		#[test]
		fn Facades_Of_Reports_Only_Cross_Plane_Pub_Use_Lines() {
			let Text = "pub use State::*;\npub use crate::X;\npub use ::Store::Cache::FactScan::Clear;\npub use Hosted::Execution::Capacity::{Background};\nuse crate::Q;\n// pub use Hosted::X in comment\n";

			let Hits = $Crate::Boundary::Scan::Facades_Of::Fn(Text);

			assert_eq!(Hits.len(), 2, "{Hits:?}");

			assert_eq!(Hits[0].0, 3);

			assert_eq!(Hits[1].0, 4);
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

			let Summary = $Crate::Boundary::Report::Fn(&Root).expect("report");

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

			assert!($Crate::Boundary::Check::Fn(&Root).is_err());

			std::fs::remove_dir_all(&Root)
				.expect("temporary tree is removed");
		}

		#[test]
		fn Current_Tree_Reports_Boundary_State() {
			let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

			let Summary = $Crate::Boundary::Report::Fn(Root).expect("report");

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
				$Crate::Boundary::Check::Fn(Root).expect("boundary gate passes");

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
