//! # Common::Boundary: the product-plane boundary gate every product Element shares
//!
//! ## Contract
//!
//! - `Rule::ForbiddenTokens::Const`: research/driver artifacts the product
//!   plane must never reference (`Keys.json`, `Keys.rs`, `Research/`,
//!   `Policy.json`, `Schema.json`, `Dictionary.json`, `Protocol.json`,
//!   `Shortcuts.json`).
//! - `Rule::TokenExceptions::Const` / `Rule::TokenAllowed::Fn(File, Token)`:
//!   product-owned sites that legitimately name one forbidden artifact: Rest's
//!   `Configuration/Source/Schema/Operation/Fn_With_Model.rs` writes
//!   `Schema.json`, and Mountain's `Configuration/Source/Library.rs` includes
//!   the Maintain FactKeys generated `Configuration/Generated/Fact/Keys.rs`
//!   table. Only those pairs are allowed; every other reference stays
//!   forbidden.
//! - `Rule::FacadeRoots::Const` / `Rule::FacadeExceptions::Const` /
//!   `Rule::FacadeRoot::Fn(Line)` / `Rule::FacadeAllowed::Fn(File, Root)`:
//!   cross-plane `pub use` facades (leading `::` or an external crate root) are
//!   refused unless their `(file, root)` pair is explicitly allowlisted; local
//!   one-item-per-file barrel re-exports are allowed.
//! - `Rule::ForbiddenDeps::Const`: research/driver crates a product Element
//!   must never depend on (`Water`, `Schema`, `Policy`, `Extension`, `Harness`,
//!   `Oracle`, `Shock`, `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`,
//!   `Script`, `Compile`, `Keys`, `Research`, `Driver`); `Water` is a retired
//!   research archive excluded from the root Cargo workspace and stays in the
//!   forbidden list.
//! - `Scan::Scan_Text::Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered
//!   forbidden token hits in code lines; `//` comments are not facts and a
//!   token matches only as a whole file-name token (`StorageKeys.rs` is not
//!   `Keys.rs`).
//! - `Scan::Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden dependency names
//!   declared under `[dependencies]`, `[build-dependencies]` or
//!   `[dev-dependencies]`, including target-specific tables, subtables and
//!   dotted keys.
//! - `Scan::Facades_Of::Fn(Text) -> Vec<(usize, String)>`: cross-plane `pub
//!   use` facade lines found in product source parsed with `syn` (leading `::`
//!   or an external crate root); local barrel re-exports are allowed.
//! - `Report::Fn(Root) -> Result<Summary::ReportSummaryRow, String>`: scans
//!   `Configuration/Source` and `Configuration/Build.rs` for forbidden
//!   references, `Keys`/`Research` files, forbidden dependencies, local
//!   classification ledgers (`Configuration/Classification.json`,
//!   `Configuration/RouteState.json`), cross-plane `pub use` facades (filtered
//!   by `Rule::FacadeAllowed`), the silent-null scan
//!   (`Store::Foundation::State::Discard::Scanning::Scan_Source::Fn`), and requires `README.md`
//!   to declare the Product plane.
//! - `Report::With::Fn(Root, Silent_Scan) -> Result<Summary::ReportSummaryRow,
//!   String>`: the same report with the silent-null scan optional (an Element
//!   without a `Store` dependency passes `false`).
//! - `Report::Summary::ReportSummaryRow::Passed`: no forbidden references,
//!   files, dependencies, local ledgers or cross-plane facades, `Silent == 0`
//!   and `Plane_Declared`.
//! - `Check::Fn(Root) -> Result<String, String>`: hard gate.
//! - `Check::Named::Fn(Root, Name, Silent_Scan) -> Result<String, String>`:
//!   hard gate refusing as `<Name>_boundary refused: <detail>`.
//! - `Boundary_Tests!(<Crate>)`: expands the shared boundary test functions in
//!   an Element's `Test/Boundary.rs`.
//! - `Boundary_Helper_Tests!(<Crate>)`: expands the shared helper tests
//!   (`Scan::Scan_Text::Fn`, `Scan::Deps_Of::Fn`, `Scan::Facades_Of::Fn`) for a
//!   variant gate whose `Report` signature differs.
//! - `Files::Rust_Files::Fn(Dir, Out)` and `Files::Named_Files::Fn(Dir, Names,
//!   Out)`: recursive file collectors shared by the Element boundary gates;
//!   `Rust_Files` appends in sorted path order and `Named_Files` reports
//!   `/`-normalised paths so a report row is identical on every OS.
//! - `Files::Research_Files::Fn(Root, Out)`: collects research-named files
//!   (`Keys.json`, `Keys.rs`) under `Root`'s `Configuration` and `Source`
//!   trees, excluding product source modules
//!   (`Configuration/Source/**/Keys.rs`) and product-owned allowed paths
//!   (`Rule::TokenAllowed`).
//! - `MUST NOT` read a source key to decide.
//! - The flat `Boundary::*` aliases below (`Check`, `Report`, `Summary`,
//!   `FORBIDDEN_TOKENS`, `FORBIDDEN_DEPS`, `TOKEN_EXCEPTIONS`, `Token_Allowed`,
//!   `Passed_Base`, `Detail_Prefix`, `Report_With`, `Check_Named`,
//!   `Rust_Files`, `Named_Files`, `Deps_Of`, `Facades_Of`, `Scan_Text`) keep
//!   direct `Common::Boundary::*` callers working; new code uses the
//!   hierarchical paths.
//!
//! ## Limits
//!
//! - `Scan_Text` and `Deps_Of` scan text, not a Rust AST; `//` comments
//!   outside string and char literals are stripped. `Facades_Of` and
//!   `FacadeRoot` parse Rust with `syn`, so comments never produce facades.
//! - Does not read a generated tree; product gates read Maintain-owned
//!   generated tables.
//! - `Scan_Source` counts AST-visible exact null-return forms only; comments,
//!   string literals, match patterns and expression-macro bodies are not facts,
//!   and intentional nulls use `Discard::Ack::Fn` / `Discard::Ack_With::Fn`.
//!
//! Because: every product Element carried its own copy of this gate; one owner
//! keeps the forbidden lists and report format from drifting apart.

/// Generates the shared `Boundary_Tests!` macro.
mod Tests;

/// Generates the shared `Boundary_Helper_Tests!` macro.
mod Helper_Tests;

/// Hard boundary gate (`Check::Fn`) and the named gate (`Check::Named::Fn`).
pub mod Check;

/// Recursive file collectors shared by the boundary gates.
pub mod Files;

/// Product-plane boundary report (`Report::Fn`, `Report::With::Fn`,
/// `Report::Summary::ReportSummaryRow`).
pub mod Report;

/// Forbidden-artifact and dependency policy constants.
pub mod Rule;

/// Boundary text and manifest scanners.
pub mod Scan;

pub use Check::{Fn as Check, Named::Fn as Check_Named};
pub use Files::{Named_Files::Fn as Named_Files, Rust_Files::Fn as Rust_Files};
pub use Report::{
	Detail_Prefix::Fn as Detail_Prefix,
	Fn as Report,
	Passed_Base::Fn as Passed_Base,
	Summary::ReportSummaryRow as Summary,
	With::Fn as Report_With,
};
pub use Rule::{
	ForbiddenDeps::Const as FORBIDDEN_DEPS,
	ForbiddenTokens::Const as FORBIDDEN_TOKENS,
	TokenAllowed::Fn as Token_Allowed,
	TokenExceptions::Const as TOKEN_EXCEPTIONS,
};
pub use Scan::{
	Deps_Of::Fn as Deps_Of,
	Facades_Of::Fn as Facades_Of,
	Scan_Text::Fn as Scan_Text,
};
