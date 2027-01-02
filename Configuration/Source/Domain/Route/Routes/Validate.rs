//! # Route::Routes::Validate: validates the canonical route table

/// Validates the canonical route table: unique identities, closed policies,
/// known bases, known presets and unique extra presets.
pub fn Fn() -> Result<(), String> {
	super::super::Presets::Validate::Fn()?;

	super::super::Dimension::Validate()?;

	for (Index, Row) in super::Const::Const.iter().enumerate() {
		if Row.ID.is_empty()
			|| Row.Shell.is_empty()
			|| Row.Workbench.is_empty()
			|| Row.ExtensionHost.is_empty()
			|| Row.Transport.is_empty()
			|| Row.Compile.is_empty()
		{
			return Err(format!("route row {} has an empty field", Index));
		}

		if super::Const::Const.iter().skip(Index + 1).any(|Each| Each.ID == Row.ID) {
			return Err(format!("duplicate route identity {}", Row.ID));
		}
	}

	for (Index, Row) in super::Named_Rows::Const.iter().enumerate() {
		if Row.Name.is_empty() {
			return Err(format!("named route row {} has an empty name", Index));
		}

		if super::Named_Rows::Const.iter().skip(Index + 1).any(|Each| Each.Name == Row.Name) {
			return Err(format!("duplicate named route {}", Row.Name));
		}

		if super::Const::Const.iter().any(|Each| Each.ID == Row.Name) {
			return Err(format!(
				"named route {} shadows a numbered route",
				Row.Name
			));
		}

		if !Row.Base.is_empty() {
			if super::Find::Fn(Row.Base).is_none() {
				return Err(format!(
					"named route {} has unknown base {}",
					Row.Name, Row.Base
				));
			}

			if let Some(Base) = super::Find::Fn(Row.Base) {
				if Row.Policy != Base.Policy {
					return Err(format!(
						"named route {} policy {:?} disagrees with base route {} policy {:?}",
						Row.Name, Row.Policy, Row.Base, Base.Policy
					));
				}
			}
		} else if !super::super::Presets::Const::Const.iter().any(|Each| Each.Name == Row.Name) {
			return Err(format!(
				"named route {} has no preset or base",
				Row.Name
			));
		}
	}

	for (Index, Row) in super::Extra_Presets::Const.iter().enumerate() {
		if Row.Name.is_empty()
			|| Row.Shell.is_empty()
			|| Row.Workbench.is_empty()
			|| Row.ExtensionHost.is_empty()
			|| Row.Transport.is_empty()
			|| Row.Compile.is_empty()
		{
			return Err(format!("extra preset {} has an empty field", Index));
		}

		if super::super::Presets::Const::Const.iter().any(|Each| Each.Name == Row.Name) {
			return Err(format!("extra preset {} shadows a preset", Row.Name));
		}

		if super::Extra_Presets::Const
			.iter()
			.skip(Index + 1)
			.any(|Each| Each.Name == Row.Name)
		{
			return Err(format!("duplicate extra preset {}", Row.Name));
		}
	}

	for (Index, Row) in super::Representative::Const.iter().enumerate() {
		if Row.0.is_empty() || Row.1.is_empty() {
			return Err(format!(
				"representative row {} has an empty field",
				Index
			));
		}

		if !super::super::Presets::Const::Const.iter().any(|Each| Each.Name == Row.0) {
			return Err(format!(
				"representative row {} names an unknown preset",
				Row.0
			));
		}

		if super::Find::Fn(Row.1).is_none() {
			return Err(format!(
				"representative row {} names an unknown route {}",
				Row.0, Row.1
			));
		}

		if super::Representative::Const.iter().skip(Index + 1).any(|Each| Each.0 == Row.0) {
			return Err(format!("duplicate representative preset {}", Row.0));
		}

		if let (Some(Preset), Some(Route)) = (
			super::super::Presets::Const::Const.iter().find(|Each| Each.Name == Row.0),
			super::Find::Fn(Row.1),
		) {
			if Preset.ExtensionHost != Route.ExtensionHost {
				return Err(format!(
					"representative row {}: preset ExtensionHost={} disagrees with route {} ExtensionHost={}",
					Row.0, Preset.ExtensionHost, Row.1, Route.ExtensionHost
				));
			}

			if Preset.Workbench == "Server" {
				let Server_Compile =
					Route.Compile.iter().any(|Each| *Each == "Server")
						&& !Route.Compile.iter().any(|Each| {
							matches!(*Each, "Static" | "IPC" | "ExtensionHost")
						});

				if Route.Workbench != "Server"
					|| Route.Transport != "ServerWS"
					|| !Server_Compile
				{
					return Err(format!(
						"representative row {}: a Server workbench preset must map to a Server route with Workbench=Server, ExtensionHost=ServerNode, Transport=ServerWS and Compile=Server (got {} Workbench={} ExtensionHost={} Transport={} Compile={})",
						Row.0,
						Row.1,
						Route.Workbench,
						Route.ExtensionHost,
						Route.Transport,
						Route.Compile.join(",")
					));
				}

				if Route.Status != "wired" {
					return Err(format!(
						"representative row {}: the Server workbench route {} must declare Status=wired (got {})",
						Row.0, Row.1, Route.Status
					));
				}
			}

			let Named = super::Named_Rows::Const
				.iter()
				.find(|Each| Each.Base.is_empty() && Each.Name == Row.0);

			if let Some(Named) = Named {
				if Named.Policy != Route.Policy {
					return Err(format!(
						"representative row {}: named preset policy {:?} disagrees with representative route {} policy {:?}",
						Row.0, Named.Policy, Row.1, Route.Policy
					));
				}
			} else {
				return Err(format!(
					"representative row {}: preset has no named route row",
					Row.0
				));
			}
		}
	}

	for Preset in super::super::Presets::Const::Const.iter() {
		if !super::Named_Rows::Const
			.iter()
			.any(|Each| Each.Base.is_empty() && Each.Name == Preset.Name)
		{
			return Err(format!("preset {} has no named route row", Preset.Name));
		}

		if !super::Representative::Const.iter().any(|Each| Each.0 == Preset.Name) {
			return Err(format!(
				"preset {} has no representative route row",
				Preset.Name
			));
		}
	}

	Ok(())
}
