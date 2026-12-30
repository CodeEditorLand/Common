//! # Common::Boundary::Helper_Tests: the shared `Boundary_Helper_Tests!` macro
//!
//! ## Contract
//!
//! - `Boundary_Helper_Tests!(<Crate>)`: expands the shared helper tests
//!   (`Scan::Scan_Text::Fn`, `Scan::Deps_Of::Fn`, `Scan::Facades_Of::Fn`) for a
//!   variant gate whose `Report` signature differs.

/// Generates the shared helper tests for a boundary gate variant whose
/// `Report` signature differs from the standard one.
#[macro_export]
macro_rules! Boundary_Helper_Tests {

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
		fn Facades_Of_Reports_Only_Cross_Plane_Pub_Use_Lines() {
			let Text = "pub use State::*;\npub use crate::X;\npub use ::Store::Cache::FactScan::Clear;\npub use Hosted::Execution::Capacity::{Background};\nuse crate::Q;\n// pub use Hosted::X in comment\n";

			let Hits = $Crate::Boundary::Scan::Facades_Of::Fn(Text);

			assert_eq!(Hits.len(), 2, "{Hits:?}");

			assert_eq!(Hits[0].0, 3);

			assert_eq!(Hits[1].0, 4);
		}
	};
}
