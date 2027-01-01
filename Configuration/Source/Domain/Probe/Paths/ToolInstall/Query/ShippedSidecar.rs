//! # Probe::ToolInstall::Query::ShippedSidecar: Returns the sidecar filename for `ExecutableName`

/// Returns the sidecar filename for `ExecutableName`.
pub fn Fn(ExecutableName: &str) -> Option<&'static str> {
	super::Rows::Fn(super::super::Environment::Shipped::Const)
		.find(|Row| {
			Row.Kind
				== super::super::Shape::Kind::ShapeKindEnum::ExecutableRelative
				&& Row.Path == ExecutableName
		})
		.map(|Row| Row.Path)
}

use std::path::PathBuf;
