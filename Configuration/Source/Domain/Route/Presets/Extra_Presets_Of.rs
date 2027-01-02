//! # Route::Presets::Extra_Presets_Of: private derived view selector for the two extra presets

pub(super) const fn Fn() -> [super::Row::Struct; 2] {
	let mut Out: [super::Row::Struct; 2] = [super::Empty::Const; 2];

	let mut Index = 0usize;

	let mut Out_Index = 0usize;

	while Index < super::Rows::Const.len() {
		if matches!(super::Rows::Const[Index].Kind, super::Kind::Enum::ExtraPreset) {
			Out[Out_Index] = super::Rows::Const[Index];

			Out_Index += 1;
		}

		Index += 1;
	}

	Out
}
