//! # Common::Boundary: the product-plane boundary gate every product Element shares
//!
//! ## Contract
//!
//! - `Rule::ForbiddenTokens::Const`: research/driver artifacts the product
//!   plane must never reference (`Keys.json`, `Keys.rs`, `Research/`,
//!   `Policy.json`, `Schema.json`, `Dictionary.json`, `Protocol.json`,
//!   `Shortcuts.json`).
//! - `Rule::TokenExceptions::Const` / `Rule::TokenAllowed::Fn(File, Token)`:
//!   product-owned writers that legitimately name one forbidden artifact:
//!   Rest's `Configuration/Source/Schema.rs` owns the schema model and writes
//!   `Schema.json` when Water calls it. The writer is allowed; product reads of
//!   Water's ledger stay forbidden.
//! - `Rule::ForbiddenDeps::Const`: research/driver crates a product Element
//!   must never depend on (`Water`, `Schema`, `Policy`, `Extension`, `Harness`,
//!   `Oracle`, `Shock`, `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`,
//!   `Script`, `Compile`, `Keys`, `Research`, `Driver`).
//! - `Scan::Scan_Text::Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered
//!   forbidden token hits in code lines; `//` comments are not facts.
//! - `Scan::Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden dependency names
//!   declared under `[dependencies]`, `[build-dependencies]` or
//!   `[dev-dependencies]`, including target-specific tables, subtables and
//!   dotted keys.
//! - `Scan::Facades_Of::Fn(Text) -> Vec<(usize, String)>`: `pub use` facade
//!   lines found in product source.
//! - `Report::Fn(Root) -> Result<Summary::Struct, String>`: scans
//!   `Configuration/Source` and `Configuration/Build.rs` for forbidden
//!   references, `Keys`/`Research` files, forbidden dependencies, local
//!   classification ledgers (`Configuration/Classification.json`,
//!   `Configuration/RouteState.json`), `pub use` facades, the silent-null scan
//!   (`Store::Foundation::Discard::Scan_Source::Fn`), and requires `README.md`
//!   to declare the
//!   Product plane.
//! - `Report::With::Fn(Root, Silent_Scan) -> Result<Summary::Struct, String>`:
//!   the same report with the silent-null scan optional (an Element without a
//!   `Store` dependency passes `false`).
//! - `Report::Summary::Struct::Passed`: no forbidden references, files,
//!   dependencies, local ledgers or facades, `Silent == 0` and
//!   `Plane_Declared`.
//! - `Check::Fn(Root) -> Result<String, String>`: hard gate.
//! - `Check::Named::Fn(Root, Name, Silent_Scan) -> Result<String, String>`:
//!   hard gate refusing as `<Name>_boundary refused: <detail>`.
//! - `Boundary_Tests!(<Crate>)`: expands the shared boundary test functions in
//!   an Element's `Test/Boundary.rs`.
//! - `Boundary_Helper_Tests!(<Crate>)`: expands the shared helper tests
//!   (`Scan::Scan_Text::Fn`, `Scan::Deps_Of::Fn`, `Scan::Facades_Of::Fn`) for
//!   a variant gate whose `Report` signature differs.
//! - `Files::Rust_Files::Fn(Dir, Out)` and `Files::Named_Files::Fn(Dir, Names,
//!   Out)`: recursive file collectors shared by the Element boundary gates;
//!   `Rust_Files` appends in sorted path order and `Named_Files` reports
//!   `/`-normalised paths so a report row is identical on every OS.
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
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Does not read a generated tree; Water ledgers stay with the caller.
//! - `Scan_Source` counts exact null-return forms only.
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
/// `Report::Summary::Struct`).
pub mod Report;

/// Forbidden-artifact and dependency policy constants.
pub mod Rule;

/// Boundary text and manifest scanners.
pub mod Scan;

pub use Check::Fn as Check;
pub use Check::Named::Fn as Check_Named;
pub use Files::Named_Files::Fn as Named_Files;
pub use Files::Rust_Files::Fn as Rust_Files;
pub use Report::Detail_Prefix::Fn as Detail_Prefix;
pub use Report::Fn as Report;
pub use Report::Passed_Base::Fn as Passed_Base;
pub use Report::Summary::Struct as Summary;
pub use Report::With::Fn as Report_With;
pub use Rule::ForbiddenDeps::Const as FORBIDDEN_DEPS;
pub use Rule::ForbiddenTokens::Const as FORBIDDEN_TOKENS;
pub use Rule::TokenAllowed::Fn as Token_Allowed;
pub use Rule::TokenExceptions::Const as TOKEN_EXCEPTIONS;
pub use Scan::Deps_Of::Fn as Deps_Of;
pub use Scan::Facades_Of::Fn as Facades_Of;
pub use Scan::Scan_Text::Fn as Scan_Text;
