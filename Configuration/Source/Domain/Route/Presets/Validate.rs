//! # Route::Presets::Validate: validates the unified preset table

/// Validates the unified preset table: typed rows, unique names per kind,
/// complete preset/extra fields and alias bases.
pub fn Fn() -> Result<(), String> {
	let mut Presets: Vec<&'static str> = Vec::new();

	let mut Aliases: Vec<&'static str> = Vec::new();

	let mut Extras: Vec<&'static str> = Vec::new();

	for (Index, Row) in super::Rows::Const.iter().enumerate() {
		if Row.Name.is_empty() {
			return Err(format!("preset table row {Index} has an empty name"));
		}

		match Row.Kind {
			super::Kind::Enum::Preset => {
				if Row.Shell.is_empty()
					|| Row.Workbench.is_empty()
					|| Row.ExtensionHost.is_empty()
					|| Row.Transport.is_empty()
					|| Row.Compile.is_empty()
					|| Row.Representative.is_empty()
				{
					return Err(format!("preset row {} has an empty field", Row.Name));
				}

				if !Row.Base.is_empty() {
					return Err(format!("preset row {} must not have a base route", Row.Name));
				}

				if Presets.contains(&Row.Name) {
					return Err(format!("duplicate preset row {}", Row.Name));
				}

				Presets.push(Row.Name);
			},

			super::Kind::Enum::Alias => {
				if Row.Base.is_empty() {
					return Err(format!("alias row {} has no base route", Row.Name));
				}

				if !Row.Representative.is_empty() {
					return Err(format!("alias row {} must not carry a representative route", Row.Name));
				}

				if Aliases.contains(&Row.Name) {
					return Err(format!("duplicate alias row {}", Row.Name));
				}

				Aliases.push(Row.Name);
			},

			super::Kind::Enum::ExtraPreset => {
				if Row.Shell.is_empty()
					|| Row.Workbench.is_empty()
					|| Row.ExtensionHost.is_empty()
					|| Row.Transport.is_empty()
					|| Row.Compile.is_empty()
				{
					return Err(format!("extra preset row {} has an empty field", Row.Name));
				}

				if !Row.Base.is_empty() || !Row.Representative.is_empty() {
					return Err(format!("extra preset row {} must not carry a base or representative route", Row.Name));
				}

				if Extras.contains(&Row.Name) {
					return Err(format!("duplicate extra preset row {}", Row.Name));
				}

				Extras.push(Row.Name);
			},
		}
	}

	Ok(())
}
