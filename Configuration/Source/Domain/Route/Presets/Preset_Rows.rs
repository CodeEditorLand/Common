//! # Route::Presets::Preset_Rows: private derived view selector for the 23 preset rows

pub(super) const fn Fn() -> [super::Row::Struct; 23] {
	let mut Out: [super::Row::Struct; 23] = [super::Empty::Const; 23];

	let mut Index = 0usize;

	let mut Out_Index = 0usize;

	while Index < super::Rows::Const.len() {
		if matches!(super::Rows::Const[Index].Kind, super::Kind::Enum::Preset) {
			Out[Out_Index] = super::Rows::Const[Index];

			Out_Index += 1;
		}

		Index += 1;
	}

	Out
}
