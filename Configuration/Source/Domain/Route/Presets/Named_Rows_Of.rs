//! # Route::Presets::Named_Rows_Of: private derived view selector for the 35 named rows

pub(super) const fn Fn() -> [super::Row::Struct; 35] {
	let mut Out: [super::Row::Struct; 35] = [super::Empty::Const; 35];

	let mut Index = 0usize;

	let mut Out_Index = 0usize;

	while Index < super::Rows::Const.len() {
		if !matches!(super::Rows::Const[Index].Kind, super::Kind::Enum::ExtraPreset) {
			Out[Out_Index] = super::Rows::Const[Index];

			Out_Index += 1;
		}

		Index += 1;
	}

	Out
}
