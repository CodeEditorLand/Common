//! # Common::Localization::LocaleLabels: the single authored locale display-label registry
//!
//! ## Contract
//!
//! - `LOCALE_LABELS`: every accepted locale identifier alias (lowercase) mapped
//!   to its human-readable display label, sorted by alias.
//! - `Maintain::Tools::NLS::Projection` folds these rows with the upstream
//!   `build/lib/i18n.ts` locale registry into the generated typed Rust and
//!   TypeScript projections (`Common::Generated::NLS::Locales` and Sky's
//!   `Generated/NLS/Locales.ts`).
//!
//! ## Limits
//!
//! - The pinned upstream tree declares language-pack ids, folder names and
//!   translation ids (`defaultLanguages` and `extraLanguages` in
//!   `Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts`) but no display
//!   labels, so the labels themselves remain authored here rather than derived.
//! - Lookup is ASCII case-insensitive; unknown identifiers echo themselves at
//!   the consumer.
//!
//! Because: one registry in the localization contract owner holds the display
//! labels; `Common::Localization::Resolver::Locale_Label` and every generated
//! projection consume it instead of keeping a private `match` table.

/// Locale identifier alias (lowercase) to display label, sorted by alias.
pub const LOCALE_LABELS:&[(&str, &str)] = &[
	("ar", "العربية"),

	("bg", "Български"),

	("bn", "বাংলা"),

	("ca", "Català"),

	("cs", "Čeština"),

	("cs-cz", "Čeština"),

	("da", "Dansk"),

	("de", "Deutsch"),

	("de-de", "Deutsch"),

	("el", "Ελληνικά"),

	("en", "English (US)"),

	("en-gb", "English (UK)"),

	("en-us", "English (US)"),

	("es", "Español"),

	("es-es", "Español"),

	("et", "Eesti"),

	("fa", "فارسی"),

	("fi", "Suomi"),

	("fr", "Français"),

	("fr-fr", "Français"),

	("he", "עברית"),

	("hi", "हिन्दी"),

	("hr", "Hrvatski"),

	("hu", "Magyar"),

	("id", "Bahasa Indonesia"),

	("it", "Italiano"),

	("it-it", "Italiano"),

	("ja", "日本語"),

	("ja-jp", "日本語"),

	("ko", "한국어"),

	("ko-kr", "한국어"),

	("lt", "Lietuvių"),

	("lv", "Latviešu"),

	("nb", "Norsk bokmål"),

	("nl", "Nederlands"),

	("nl-nl", "Nederlands"),

	("no", "Norsk bokmål"),

	("pl", "Polski"),

	("pl-pl", "Polski"),

	("pt", "Português (Portugal)"),

	("pt-br", "Português (Brasil)"),

	("pt-pt", "Português (Portugal)"),

	("ro", "Română"),

	("ru", "Русский"),

	("ru-ru", "Русский"),

	("sk", "Slovenčina"),

	("sl", "Slovenščina"),

	("sr", "Српски"),

	("sv", "Svenska"),

	("sv-se", "Svenska"),

	("ta", "தமிழ்"),

	("th", "ไทย"),

	("tr", "Türkçe"),

	("tr-tr", "Türkçe"),

	("uk", "Українська"),

	("uk-ua", "Українська"),

	("vi", "Tiếng Việt"),

	("zh-cn", "中文(简体)"),

	("zh-hans", "中文(简体)"),

	("zh-hant", "中文(繁體)"),

	("zh-tw", "中文(繁體)"),
];
