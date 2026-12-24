//! # Probe::ToolInstall::Query::ShippedSidecar: Returns the sidecar filename for `ExecutableName`

use std::path::PathBuf;

/// Returns the sidecar filename for `ExecutableName`.
pub fn Fn(ExecutableName:&str) -> Option<&'static str> {
	super::Rows::Fn(super::super::Environment::Shipped::Const)
		.find(|Row| {
			Row.super::super::Shape::Kind::Enum == super::super::Shape::Kind::Enum::ExecutableRelative && Row.Path == ExecutableName
		})
		.map(|Row| Row.Path)
}
