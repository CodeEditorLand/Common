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
	pub VSCODE_NLS_CONFIG: Option<String>,

	/// Raw `VSLANG` value.
	pub VSLANG: Option<String>,

	/// Raw `LC_ALL` value.
	pub LC_ALL: Option<String>,

	/// Raw `LC_MESSAGES` value.
	pub LC_MESSAGES: Option<String>,

	/// Raw `LANG` value.
	pub LANG: Option<String>,
}

/// A non-blank candidate, preserving its original text.
fn Non_Empty(Value: Option<&str>) -> Option<&str> {
	Value.filter(|Candidate| !Candidate.trim().is_empty())
}

/// Normalizes one locale identifier to the VS Code language-pack spelling.
pub fn NormalizeLanguage(Value: &str) -> String {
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
	Configured: Option<&str>,

	Environment: &Language_Environment,

	Fallback: Option<&str>,
) -> String {
	if let Some(Locale) = Non_Empty(Configured) {
		return NormalizeLanguage(Locale);
	}

	if let Some(Config) = Non_Empty(Environment.VSCODE_NLS_CONFIG.as_deref()) {
		if let Ok(Parsed) = serde_json::from_str::<serde_json::Value>(Config) {
			for Key in ["resolvedLanguage", "userLocale", "locale"] {
				if let Some(Locale) = Hosted::JSON::Field::Str::Fn(&Parsed, Key)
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
		// Normalization is a closed, idempotent canonicalizer: lowercase,
		// separator-free, region-fallback aware and total (empty/C/POSIX ->
		// en).
		for Raw in [
			"de_DE.UTF-8",
			"de_DE.UTF-8@euro",
			"zh_CN.UTF-8",
			"zh-Hant-HK",
			"zh-Hant",
			"pt_BR",
			"pt_PT",
			"fr_FR",
			"en_US",
			"en-GB",
			"C",
			"POSIX",
			"",
			"   ",
		] {
			let Normalized = NormalizeLanguage(Raw);

			assert!(!Normalized.is_empty(), "{Raw:?} normalizes to a language");

			assert_eq!(
				NormalizeLanguage(&Normalized),
				Normalized,
				"{Raw:?} normalization is idempotent"
			);

			assert_eq!(
				Normalized,
				Normalized.to_lowercase(),
				"{Raw:?} is lowercase"
			);

			assert!(
				!Normalized.contains('_')
					&& !Normalized.contains('.')
					&& !Normalized.contains('@'),
				"{Raw:?} is canonical"
			);
		}

		assert_eq!(
			NormalizeLanguage("zh-Hant-HK"),
			NormalizeLanguage("zh-Hant")
		);

		assert_eq!(NormalizeLanguage("C"), NormalizeLanguage(""));

		assert_eq!(NormalizeLanguage("POSIX"), NormalizeLanguage(""));

		assert_eq!(
			NormalizeLanguage("de_DE.UTF-8"),
			NormalizeLanguage("de_DE.UTF-8@euro")
		);
	}

	#[test]
	fn resolves_configured_then_nls_then_environment_then_fallback() {
		let Mutually_Exclusive = Language_Environment {
			VSLANG: Some("fr_FR".to_string()),
			..Language_Environment::default()
		};

		assert_eq!(
			ResolveLanguage(Some("de_DE.UTF-8"), &Mutually_Exclusive, None),
			"de"
		);

		let NLS = Language_Environment {
			VSCODE_NLS_CONFIG:Some(
				r#"{"resolvedLanguage":"zh_CN","userLocale":"fr","locale":"de"}"#
					.to_string(),
			),
			..Language_Environment::default()
		};

		assert_eq!(ResolveLanguage(None, &NLS, None), "zh-cn");

		let Invalid_NLS = Language_Environment {
			VSCODE_NLS_CONFIG: Some("not-json".to_string()),

			VSLANG: Some("fr_FR".to_string()),
			..Language_Environment::default()
		};

		assert_eq!(ResolveLanguage(None, &Invalid_NLS, None), "fr");

		let Posix = Language_Environment {
			VSLANG: Some("  ".to_string()),

			LC_ALL: Some("zh_TW.UTF-8".to_string()),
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
			LANG: Some("C".to_string()),
			..Language_Environment::default()
		};

		assert_eq!(ResolveLanguage(None, &C, Some("fr_CA")), "en");

		assert_eq!(
			ResolveLanguage(None, &Language_Environment::default(), None),
			"en"
		);
	}
}
