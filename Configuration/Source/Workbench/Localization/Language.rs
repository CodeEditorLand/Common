//! # Localization::Language: the shared runtime UI-language resolver
//!
//! ## Contract
//!
//! - `NormalizeLanguage(<Value>) -> String`: normalizes one locale identifier
//!   to the VS Code language-pack spelling: trims, strips the POSIX encoding
//!   and modifier (`de_DE.UTF-8@euro` -> `de`), lowercases, maps `_` to `-`,
//!   treats `C`/`POSIX`/empty as `en`, collapses English variants to `en`, maps
//!   Chinese variants to `zh-cn`/`zh-tw` (Traditional for `hant`, `-tw`, `-hk`,
//!   `-mo`), keeps `pt-br`, and otherwise keeps only the language subtag
//!   (`de-de` -> `de`).
//! - `ResolveLanguage(<Configured>, <Environment>, <Fallback>) -> String`:
//!   precedence is a non-empty configured locale, then `VSCODE_NLS_CONFIG`
//!   (`resolvedLanguage`/`userLocale`/`locale`), then `VSLANG`, `LC_ALL`,
//!   `LC_MESSAGES` and `LANG` from `Environment`, then `Fallback`, defaulting
//!   to `en`; every candidate is normalized through `NormalizeLanguage`.
//! - `MUST` stay the one Rust implementation consumed by Mountain and any other
//!   Rust host; hosts own the environment reads and pass the candidate values
//!   in. It mirrors `Element/Common/TypeScript/Function/ResolveLanguage.ts`.
//!
//! ## Limits
//!
//! - Reads no environment, CLI or filesystem itself: `Environment`,
//!   `Configured` and `Fallback` are supplied by the host.
//! - Malformed `VSCODE_NLS_CONFIG` JSON is ignored and the next candidate wins.
//! - A present `C`/`POSIX` environment candidate normalizes to `en` and wins
//!   over `Fallback`; only absent or blank candidates reach the fallback.

/// Host locale environment candidates read by the caller.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Language_Environment {

	/// Raw `VSCODE_NLS_CONFIG` JSON text, when the host provides it.
	pub VSCODE_NLS_CONFIG:Option<String>,

	/// Raw `VSLANG` value.
	pub VSLANG:Option<String>,

	/// Raw `LC_ALL` value.
	pub LC_ALL:Option<String>,

	/// Raw `LC_MESSAGES` value.
	pub LC_MESSAGES:Option<String>,

	/// Raw `LANG` value.
	pub LANG:Option<String>,
}

/// A non-blank candidate, preserving its original text.
fn Non_Empty(Value:Option<&str>) -> Option<&str> {

	Value.filter(|Candidate| !Candidate.trim().is_empty())
}

/// Normalizes one locale identifier to the VS Code language-pack spelling.
pub fn NormalizeLanguage(Value:&str) -> String {

	let Raw = Value.trim();

	if Raw.is_empty() {
		return "en".to_string();
	}

	let Without_Encoding = Raw.split('.').next().unwrap_or(Raw);

	let Without_Modifier =
		Without_Encoding.split('@').next().unwrap_or(Without_Encoding);

	let Normalized = Without_Modifier.replace('_', "-").to_ascii_lowercase();

	if Normalized.is_empty() || Normalized == "c" || Normalized == "posix" {
		return "en".to_string();
	}

	if Normalized == "en" || Normalized.starts_with("en-") {
		return "en".to_string();
	}

	if Normalized == "zh" || Normalized.starts_with("zh-") {
		if Normalized.contains("hant")

			|| Normalized.ends_with("-tw")

			|| Normalized.ends_with("-hk")

			|| Normalized.ends_with("-mo")

		{
			return "zh-tw".to_string();
		}

		return "zh-cn".to_string();
	}

	if Normalized == "pt-br" {
		return "pt-br".to_string();
	}

	Normalized
		.split('-')
		.next()
		.filter(|Each| !Each.is_empty())
		.unwrap_or("en")
		.to_string()
}

/// Resolves the UI language from the configured locale, host environment
/// candidates and fallback.
pub fn ResolveLanguage(
	Configured:Option<&str>,

	Environment:&Language_Environment,

	Fallback:Option<&str>,
) -> String {

	if let Some(Locale) = Non_Empty(Configured) {
		return NormalizeLanguage(Locale);
	}

	if let Some(Config) = Non_Empty(Environment.VSCODE_NLS_CONFIG.as_deref()) {
		if let Ok(Parsed) = serde_json::from_str::<serde_json::Value>(Config) {
			for Key in ["resolvedLanguage", "userLocale", "locale"] {
				if let Some(Locale) =
					Parsed.get(Key).and_then(serde_json::Value::as_str)

				{
					if !Locale.trim().is_empty() {
						return NormalizeLanguage(Locale);
					}
				}
			}
		}
	}

	for Value in [
		Environment.VSLANG.as_deref(),

		Environment.LC_ALL.as_deref(),

		Environment.LC_MESSAGES.as_deref(),

		Environment.LANG.as_deref(),
	] {
		if let Some(Locale) = Non_Empty(Value) {
			return NormalizeLanguage(Locale);
		}
	}

	if let Some(Locale) = Non_Empty(Fallback) {
		return NormalizeLanguage(Locale);
	}

	"en".to_string()
}

#[cfg(test)]
mod Test {
	use super::{Language_Environment, NormalizeLanguage, ResolveLanguage};

	#[test]
	fn normalizes_language_pack_spellings() {
		assert_eq!(NormalizeLanguage("de_DE.UTF-8"), "de");

		assert_eq!(NormalizeLanguage("de_DE.UTF-8@euro"), "de");

		assert_eq!(NormalizeLanguage("zh_CN.UTF-8"), "zh-cn");

		assert_eq!(NormalizeLanguage("zh-Hant-HK"), "zh-tw");

		assert_eq!(NormalizeLanguage("zh-Hant"), "zh-tw");

		assert_eq!(NormalizeLanguage("pt_BR"), "pt-br");

		assert_eq!(NormalizeLanguage("pt_PT"), "pt");

		assert_eq!(NormalizeLanguage("fr_FR"), "fr");

		assert_eq!(NormalizeLanguage("en_US"), "en");

		assert_eq!(NormalizeLanguage("en-GB"), "en");

		assert_eq!(NormalizeLanguage("C"), "en");

		assert_eq!(NormalizeLanguage("POSIX"), "en");

		assert_eq!(NormalizeLanguage(""), "en");

		assert_eq!(NormalizeLanguage("   "), "en");
	}

	#[test]
	fn resolves_configured_then_nls_then_environment_then_fallback() {
		let Mutually_Exclusive = Language_Environment {
			VSLANG:Some("fr_FR".to_string()),
			..Language_Environment::default()
		};

		assert_eq!(
			ResolveLanguage(Some("de_DE.UTF-8"), &Mutually_Exclusive, None),

			"de"
		);

		let Nls = Language_Environment {
			VSCODE_NLS_CONFIG:Some(
				r#"{"resolvedLanguage":"zh_CN","userLocale":"fr","locale":"de"}"#
					.to_string(),
			),
			..Language_Environment::default()
		};

		assert_eq!(ResolveLanguage(None, &Nls, None), "zh-cn");

		let Invalid_Nls = Language_Environment {
			VSCODE_NLS_CONFIG:Some("not-json".to_string()),

			VSLANG:Some("fr_FR".to_string()),
			..Language_Environment::default()
		};

		assert_eq!(ResolveLanguage(None, &Invalid_Nls, None), "fr");

		let Posix = Language_Environment {
			VSLANG:Some("  ".to_string()),

			LC_ALL:Some("zh_TW.UTF-8".to_string()),
			..Language_Environment::default()
		};

		assert_eq!(ResolveLanguage(None, &Posix, Some("de_DE")), "zh-tw");

		assert_eq!(
			ResolveLanguage(
				None,

				&Language_Environment::default(),

				Some("fr_CA")
			),

			"fr"
		);

		let C = Language_Environment {
			LANG:Some("C".to_string()),
			..Language_Environment::default()
		};

		assert_eq!(ResolveLanguage(None, &C, Some("fr_CA")), "en");

		assert_eq!(
			ResolveLanguage(None, &Language_Environment::default(), None),

			"en"
		);
	}
}
