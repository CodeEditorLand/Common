//! # RouteShell: the Sky shell variants mapped onto Wind's route catalog
//!
//! ## Contract
//!
//! - Declares `Row`, the one record type Rest's `Fact::RouteShell` collector
//!   and any consumer of the generated `routeShell.json` table share, `Table`
//!   (the one authored Sky shell-variant table) and `Project` (the renderer for
//!   Sky's generated `ShellTable.ts`).
//! - `MUST` keep the shell mapping authored once in `Table::Const`: Sky's
//!   generated `ShellTable.ts`, Rest's `Upstream::RouteShell` fact rows and
//!   Maintain's route fallback derive from it; no TypeScript is parsed or
//!   mirrored.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Row` owns the record shape.
//!
//! Because: Sky and Rest both need the same shell-to-route facts, and a shared
//! record type keeps the producer and consumer from drifting.

/// The shell variant row reflected from Sky's `ShellTable`.
pub mod Row;

/// The one authored Sky shell-variant table (the source of `ShellTable.ts`).
pub mod Table;

/// The TypeScript `ShellTable.ts` projection rendered from `Table::Const`.
pub mod Project;

/// The fallback shell-variant -> representative Wind route id pairs projected
/// from `Table::Const`; used only when the reflected `Upstream::RouteShell`
/// fact is absent or unreadable.
pub fn Fallback() -> Vec<(&'static str, &'static str)> { Table::Fallback() }

/// The fallback shell variant names in `Table::Const` order.
pub fn Fallback_Shells() -> Vec<&'static str> {
	Table::Const.iter().map(|Each| Each.Variant).collect()
}

/// The fallback representative route id for one shell variant.
pub fn Fallback_Route(Shell: &str) -> Option<&'static str> {
	Table::Find(Shell).map(|Each| Each.RouteID)
}
