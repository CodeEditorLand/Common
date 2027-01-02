//! # Common::RouteShell::Row: one Sky shell variant mapped onto Wind's routes
//!
//! ## Contract
//!
//! - `Row`: the single record type shared by Rest's `Fact::RouteShell`
//!   collector and any consumer of `Generated/Fact/routeShell.json`: `Variant`
//!   (the shell variant name, e.g. `Browser`, `Mountain`, `Bundled/Workbench`),
//!   `Page` (the route URL), `RouteID` (the representative Wind route id, e.g.
//!   `R1`), `Routes` (every Wind route id the shell serves), `Boot` (whether
//!   the page is bundled), `PackName` (the bundled pack name, empty when
//!   absent), `Desktop` (the embedder, `desktop` or `browser`) and `Origin`
//!   (`Common::Domain::RouteShell::Table::Const#<Variant>`, the canonical table
//!   row identity).
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream `ShellTable` entry by its stable variant identity.
//!
//! ## Limits
//!
//! - Holds no derivation logic: the collector fills it from the Common
//!   `RouteShell::Table` rows.
//!
//! Because: the shell table and its generated Sky projection originate in
//! Common; this record only carries the reflected facts.

/// One shell variant row reflected from Sky's `ShellTable`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
	/// The shell variant name (e.g. `Browser`, `Mountain`, `Bundled/Browser`).
	pub Variant: String,

	/// The route URL the shell page is served at (e.g. `/Browser`).
	pub Page: String,

	/// The representative Wind route id (e.g. `R1`, `R3`, `R33`).
	pub RouteID: String,

	/// Every Wind route id the shell serves, in declaration order.
	pub Routes: Vec<String>,

	/// Whether the page is a bundled route (emitted only with `Boot=true`).
	pub Boot: bool,

	/// The bundled pack name (`browser`, `electron`, `sessions`,
	/// `workbench`), or empty for a non-bundled row.
	pub PackName: String,

	/// The embedder identifier (`desktop` for Electron/Tauri shells,
	/// `browser` otherwise).
	pub Desktop: String,

	/// The upstream origin: `Common::Domain::RouteShell::Table::Const#<Variant>`.
	pub Origin: String,
}
