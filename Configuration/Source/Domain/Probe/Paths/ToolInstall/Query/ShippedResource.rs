//! # Probe::ToolInstall::Query::ShippedResource: Returns the bundled relative path for `ExecutableName`

use std::path::PathBuf;

/// Returns the bundled relative path for `ExecutableName`.
pub fn Fn(ExecutableName:&str) -> Option<&'static str> {
	super::Rows::Fn(super::super::Environment::Shipped::Const)
		.find(|Row| {
			Row.super::super::Shape::Kind::Enum == super::super::Shape::Kind::Enum::ResourceRelative
				&& Row.Path.ends_with(ExecutableName)
		})
		.map(|Row| Row.Path)
}
