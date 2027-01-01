//! # Probe::ToolInstall::Query::ShippedResource: Returns the bundled relative path for `ExecutableName`

/// Returns the bundled relative path for `ExecutableName`.
pub fn Fn(ExecutableName: &str) -> Option<&'static str> {
	super::Rows::Fn(super::super::Environment::Shipped::Const)
		.find(|Row| {
			Row.Kind
				== super::super::Shape::Kind::ShapeKindEnum::ResourceRelative
				&& Row.Path.ends_with(ExecutableName)
		})
		.map(|Row| Row.Path)
}

use std::path::PathBuf;
