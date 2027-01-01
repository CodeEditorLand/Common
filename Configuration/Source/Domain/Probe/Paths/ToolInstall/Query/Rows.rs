//! # Probe::ToolInstall::Query::Rows: Rows belonging to `Tool`, in table (probe) order

/// Rows belonging to `Tool`, in table (probe) order.
pub fn Fn(
	Tool: &str,
) -> impl Iterator<Item = &'static super::super::Shape::Root::ShapeRootRow> {
	super::super::Shape::Table::Const.iter().filter(move |Row| Row.Tool == Tool)
}

use std::path::PathBuf;
