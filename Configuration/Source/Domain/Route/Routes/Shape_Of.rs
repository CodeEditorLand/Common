//! # Route::Routes::Shape_Of: resolved dimensions for one route, variant, preset or alias

/// Resolved dimensions for one numbered route, variant, preset or alias.
pub fn Fn(Name: &str) -> Option<super::Shape::Struct> {
	if let Some(Row) = super::Find::Fn(Name) {
		return Some(super::Shape::Struct {
			Shell: Row.Shell,
			Workbench: Row.Workbench,
			ExtensionHost: Row.ExtensionHost,
			Transport: Row.Transport,
			Compile: Row.Compile.to_vec(),
			Axes: Row.Axes,
		});
	}

	if let Some(Row) = super::Find_Named::Fn(Name) {
		if !Row.Base.is_empty() {
			return super::Shape_Of::Fn(Row.Base);
		}
	}

	if let Some(Preset) = super::Preset_Shape::Fn(Name) {
		return Some(super::Shape::Struct {
			Shell: Preset.Shell,
			Workbench: Preset.Workbench,
			ExtensionHost: Preset.ExtensionHost,
			Transport: Preset.Transport,
			Compile: Preset.Compile,
			Axes: Preset.Axes,
		});
	}

	None
}
