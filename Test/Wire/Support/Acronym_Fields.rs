//! # Common::Test::Wire::Support::Acronym_Fields: static acronym-field scan
//!
//! ## Contract
//!
//! - `Fn() -> (usize, Vec<String>)`: scans the audited DTO sources for fields
//!   whose name ends in an uppercase acronym (`ID`, `URI`, `URL`, `IDs`,
//!   `URIs`, `URLs`), either alone or after a PascalCase prefix. Every such
//!   field MUST carry an explicit `#[serde(rename = "<camelCase>", ...)]` with
//!   the expected wire spelling and an `alias = "..."` for the legacy spelling.
//!   Returns the scanned field count and one violation per field that fails.
//!
//! ## Limits
//!
//! - Line-based scan of the audited file list only; does not parse full Rust.
//! - Fields spelled with a non-uppercase acronym suffix (for example `Uri` or
//!   `Id`) are not acronym fields; canonical fields end in `URI`, `URL` or
//!   `ID`.
//! - The audited list is the source-control, notification, session and acronym
//!   DTO families fixed by the serde casing pass; add a file here when its DTO
//!   joins the wire contract.

/// Scan the audited DTO sources and return `(scanned acronym fields,
/// violations)`.
pub fn Fn() -> (usize, Vec<String>) {

	let Root =
		Path::new(env!("CARGO_MANIFEST_DIR")).join("Configuration/Source");

	let mut Scanned = 0usize;

	let mut Violations = Vec::new();

	for Relative in {
		let Eliminated:[&str; 17] = [
			"Contract/Chat/DTO/Resource/ChatResource.rs",

			"Contract/Debug/DTO/Inspect/DebugThread.rs",

			"Contract/Diagnostic/DTO/DiagnosticChangeEvent.rs",

			"Services/Project/SourceControlManagement/DTO/Create.rs",

			"Services/Project/SourceControlManagement/DTO/GroupUpdate.rs",

			"Services/Project/SourceControlManagement/DTO/Provider.rs",

			"Services/Project/SourceControlManagement/DTO/QuickDiff/QuickDiffState.rs",

			"Services/Project/SourceControlManagement/DTO/Resource.rs",

			"Services/Project/Workspace/DTO/FileEvent/FileRenamePair.rs",

			"Services/Project/Workspace/DTO/Folder/WorkspaceFolder.rs",

			"Services/Project/Workspace/DTO/Folder/WorkspaceFolderRef.rs",

			"Services/Surface/UserInterface/DTO/Message.rs",

			"Services/Surface/UserInterface/DTO/QuickPickItem.rs",

			"Services/Surface/Window/DTO/Session/BrowserTab.rs",

			"Services/Surface/Window/DTO/Session/InputBoxSession.rs",

			"Services/Surface/Window/DTO/Session/QuickPickSession.rs",

			"Workbench/LanguageFeature/Contract/DTO/Location.rs",
		];

		Eliminated
	} {
		let Full = Root.join(Relative);

		let Text = std::fs::read_to_string(&Full)
			.unwrap_or_else(|Why| panic!("read {}: {Why}", Full.display()));

		let mut Pending = String::new();

		let mut In_Serde = false;

		for Line in Text.lines() {
			let Trimmed = Line.trim();

			if In_Serde || Trimmed.starts_with("#[serde") {
				In_Serde = !Trimmed.ends_with(")]");

				Pending.push_str(Trimmed);

				Pending.push(' ');

				continue;
			}

			if Trimmed.is_empty()

				|| Trimmed.starts_with("//")

				|| Trimmed.starts_with("#[")

			{
				continue;
			}

			if let Some(Rest) = Trimmed.strip_prefix("pub ") {
				if let Some(Colon) = Rest.find(':') {
					let Name = Rest[..Colon].trim();

					if let Some(Expected) = Camel(Name) {
						Scanned += 1;

						let Aliased = Pending.contains("alias = \"");

						if !Pending
							.contains(&format!("rename = \"{Expected}\""))

							|| !Aliased
						{
							Violations.push(format!(
								"{Relative}::{Name}: expected rename = \
								 \"{Expected}\" and alias = \"...\"; attribute was \
								 `{}`",
								Pending.trim()
							));
						}
					}
				}

				Pending.clear();

				continue;
			}

			Pending.clear();
		}
	}

	(Scanned, Violations)
}

/// The expected camelCase wire spelling of an acronym field, or `None` when
/// the field name does not end in an uppercase acronym.
fn Camel(Name:&str) -> Option<String> {

	for Token in ["URIs", "URLs", "IDs", "URI", "URL", "ID"] {
		let Some(Prefix) = Name.strip_suffix(Token) else {
			continue;
		};

		if !(Prefix.is_empty()
			|| (Prefix
				.chars()
				.next()
				.is_some_and(|First| First.is_ascii_uppercase())
				&& Prefix.chars().all(|Each| Each.is_ascii_alphanumeric())))

		{
			return None;
		}

		if Prefix.is_empty() {
			return Some(Token.to_ascii_lowercase());
		}

		let mut Prefix_Chars = Prefix.chars();

		let First =
			Prefix_Chars.next().expect("non-empty prefix").to_ascii_lowercase();

		let Rest:String = Prefix_Chars.collect();

		let mut Token_Chars = Token.chars();

		let Token_First =
			Token_Chars.next().expect("non-empty token").to_ascii_uppercase();

		let Token_Rest:String =
			Token_Chars.collect::<String>().to_ascii_lowercase();

		return Some(format!("{First}{Rest}{Token_First}{Token_Rest}"));
	}

	None
}

use std::path::Path;
