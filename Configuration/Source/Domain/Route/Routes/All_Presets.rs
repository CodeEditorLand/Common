//! # Route::Routes::All_Presets: all 25 route presets in name order

/// All 25 route presets (the 23 `Presets::Const::Const` rows plus `Routes::Extra_Presets::Const`) in
/// name order.
pub fn Fn() -> Vec<super::PresetRow::Struct> {
	let mut Rows: Vec<super::PresetRow::Struct> = super::super::Presets::Const::Const
		.iter()
		.filter_map(|Each| super::Preset_Shape::Fn(Each.Name))
		.collect();

	for Extra in super::Extra_Presets::Const.iter() {
		if let Some(Row) = super::Preset_Shape::Fn(Extra.Name) {
			Rows.push(Row);
		}
	}

	Rows.sort_by(|Left, Right| Left.Name.cmp(Right.Name));

	Rows
}
