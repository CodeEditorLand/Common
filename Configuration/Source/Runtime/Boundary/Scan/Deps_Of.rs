//! # Common::Boundary::Scan::Deps_Of: forbidden dependency scan

/// Forbidden dependency names declared in a Cargo manifest.
///
/// Covers the three dependency tables, target-specific variants, subtable
/// declarations (`[dependencies.Water]`) and dotted keys
/// (`Water.workspace = true`).
pub fn Fn(Manifest: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Section = String::new();

	for Line in Manifest.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with('[') && Trimmed.ends_with(']') {
			if let Some(Header) = Trimmed
				.strip_prefix('[')
				.and_then(|Item| Item.strip_suffix(']'))
			{
				if let Some((Parent, Name)) = Header.rsplit_once('.') {
					if super::super::Rule::ForbiddenDeps::Const.contains(&Name)
						&& Hosted::Workspace::Dependency_Sections::Is_Parent(Parent)
					{
						Out.push(format!("{}:{}", Trimmed, Name));
					}
				}
			}

			Section = Trimmed.to_string();

			continue;
		}

		if !Hosted::Workspace::Dependency_Sections::Is_Header(&Section) {
			continue;
		}

		let Name = Trimmed
			.split('=')
			.next()
			.unwrap_or("")
			.trim()
			.split('.')
			.next()
			.unwrap_or("")
			.trim();

		if super::super::Rule::ForbiddenDeps::Const.contains(&Name) {
			Out.push(format!("{}:{}", Section, Name));
		}
	}

	Out
}
