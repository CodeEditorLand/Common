//! # Route::Routes::Preset_Shape: resolved preset dimensions and axes for one preset name

/// Resolved preset dimensions and axes for one preset name (the 23
/// `Presets::Const::Const` rows plus `Routes::Extra_Presets::Const`).
pub fn Fn(Name: &str) -> Option<super::PresetRow::Struct> {
	if let Some(Preset) =
		super::super::Presets::Const::Const.iter().find(|Each| Each.Name == Name)
	{
		return Some(super::PresetRow::Struct {
			Name: Preset.Name,
			Shell: Preset.Shell,
			Workbench: Preset.Workbench,
			ExtensionHost: Preset.ExtensionHost,
			Transport: Preset.Transport,
			Compile: Preset.Compile.to_vec(),
			Axes: Preset.Axes,
		});
	}

	if let Some(Extra) = super::Find_Extra_Preset::Fn(Name) {
		return Some(super::PresetRow::Struct {
			Name: Extra.Name,
			Shell: Extra.Shell,
			Workbench: Extra.Workbench,
			ExtensionHost: Extra.ExtensionHost,
			Transport: Extra.Transport,
			Compile: Extra.Compile.to_vec(),
			Axes: Extra.Axes,
		});
	}

	None
}
