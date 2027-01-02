//! # Route::Presets::Representative_Rows: private derived view selector for the 23 representatives

pub(super) const fn Fn() -> [(&'static str, &'static str); 23] {
	let mut Out: [(&'static str, &'static str); 23] = [("", ""); 23];

	let mut Index = 0usize;

	let mut Out_Index = 0usize;

	while Index < super::Rows::Const.len() {
		if matches!(super::Rows::Const[Index].Kind, super::Kind::Enum::Preset) {
			Out[Out_Index] = (super::Rows::Const[Index].Name, super::Rows::Const[Index].Representative);

			Out_Index += 1;
		}

		Index += 1;
	}

	Out
}
