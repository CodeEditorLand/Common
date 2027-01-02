//! # Telemetry::Schema::Lookup::Mark: resolve a browser mark id to its synthetic row

/// Resolve a browser mark id to its synthetic row.
pub fn Fn(ID: &str) -> Option<&'static str> {
	MARKS.iter().find(|Each| **Each == ID).copied()
}

use super::super::Mark::Table::Const as MARKS;
