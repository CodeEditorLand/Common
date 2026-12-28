//! # Common::Localization::Resolver: the one runtime localization resolver
//!
//! ## Contract
//!
//! - `Plan_Extension_Bundles(<Directory>, <ExtensionPath>, <Builtin>,
//!   <Locales>) -> Extension_Bundle_Plan`: chooses the installed
//!   `package.nls*.json` reads for one extension. A built-in directory covered
//!   by the generated `Generated::NLS::PackageBundles` default rows uses those
//!   typed rows (`Use_Generated`) and reads no installed default bundle
//!   (`Default_Path: None`); every other directory keeps the installed default
//!   at `package.nls.json`. `Overlay_Paths` lists the localized
//!   `package.nls.<locale>.json` candidates least specific first (the reverse
//!   of `Locales`), matching the historical overlay order.
//! - `Flatten_Bundle(&Value) -> Option<Map>`: flattens one installed bundle
//!   object (`string` or `{ "message": ... }` entries) through the shared
//!   `Hosted::ExtensionManifest::Messages` owner; a non-object is refused.
//! - `Assemble_Extension_Messages(<Directory>, <Builtin>, <Default>,
//!   <Overlays>) -> Option<Map>`: seeds the generated default rows for a
//!   built-in (or the installed default when no generated rows apply), overlays
//!   the localized bundles in order and returns `None` when nothing loaded so
//!   placeholders stay literal.
//! - `Resolve_Manifest(&mut Value, &Map) -> (u32, u32)`: whole-string `%key%`
//!   substitution and replaced/unresolved counts through
//!   `Hosted::ExtensionManifest::ResolveCounted`.
//! - `Message_Key`, `Generated_Default_Message` and
//!   `Generated_Package_Message`: the generated typed message keys
//!   (`Generated::NLS::PackageBundles`) for direct lookups; dynamic `%key%`
//!   placeholders still resolve through the assembled message table so
//!   installed/user bundles with extra keys work.
//! - `Preferred_Locales(&[String]) -> Vec<String>`: normalized display locales
//!   (lowercase, `_` to `-`, encoding stripped), English skipped, each locale
//!   followed by its language subtag, most specific first, deduplicated in
//!   first-seen order.
//! - `Substitute_Arguments(&str, &[String]) -> String`: one-pass `{0}`, `{1}`,
//!   ... substitution for `vscode.l10n` bundles; out-of-range or non-numeric
//!   placeholders stay verbatim and substituted arguments are not rescanned.
//! - `Localization_Bundle_Paths`, `Localization_Localized_Bundle_Path`,
//!   `Localization_Default_Bundle_Path`: the extension
//!   `l10n/bundle.l10n.<locale>.json` and `l10n/bundle.l10n.json` locations.
//! - `Locale_Label(&str) -> String`: the generated locale display label
//!   (`Generated::NLS::Locales::Find_Locale_Label`), echoing unknown
//!   identifiers.
//! - `MUST` keep the resolver pure: installed bundle reads stay with the host
//!   scanner that owns its IO path; this module only plans, assembles, resolves
//!   and substitutes.
//!
//! ## Limits
//!
//! - Generated bundles cover only the pinned upstream extensions and their
//!   default locale; localized `package.nls.<locale>.json` overlays are still
//!   read from the installed extension directory, and user-scope extensions
//!   always read their installed bundles.
//! - Placeholder substitution follows `Hosted::ExtensionManifest::Resolve`: a
//!   value is replaced only when the whole string is `%key%`; partial matches
//!   and unknown keys stay verbatim.
//! - Locale fallback reads the candidates the host collected; this module does
//!   not inspect the CLI, environment or filesystem.

/// One extension's installed bundle read plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extension_Bundle_Plan {

	/// Whether the generated default rows apply to this built-in directory.
	pub Use_Generated:bool,

	/// The installed `package.nls.json` to read, or `None` when the generated
	/// default rows replace it.
	pub Default_Path:Option<PathBuf>,

	/// Localized `package.nls.<locale>.json` candidates least specific first.
	pub Overlay_Paths:Vec<PathBuf>,
}

/// Whether the generated bundle table has default rows for `Directory`.
pub fn Has_Generated_Bundle(Directory:&str) -> bool {

	PackageBundles::ROWS
		.iter()
		.any(|Row| Row.Extension == Directory && Row.Locale == "default")
}

/// The generated default-locale message for one built-in directory and typed
/// key.
pub fn Generated_Default_Message(
	Directory:&str,

	Key:Message_Key,
) -> Option<&'static str> {

	PackageBundles::Find_Default_Message(Directory, Key)
}

/// The generated message for one built-in directory, locale and typed key.
pub fn Generated_Package_Message(
	Directory:&str,

	Locale:&str,

	Key:Message_Key,
) -> Option<&'static str> {

	PackageBundles::Find_Package_Message(Directory, Locale, Key)
}

/// Plan the installed bundle reads for one extension directory.
pub fn Plan_Extension_Bundles(
	Directory:&str,

	Extension_Path:&Path,

	Builtin:bool,

	Locales:&[String],
) -> Extension_Bundle_Plan {

	let Use_Generated = Builtin && Has_Generated_Bundle(Directory);

	let Default_Path = match Use_Generated {
		true => None,

		false => Some(Extension_Path.join("package.nls.json")),
	};

	let mut Overlay_Paths = Vec::new();

	// Least specific first so a `zh-cn` bundle overrides a generic `zh`.
	for Locale in Locales.iter().rev() {
		Overlay_Paths
			.push(Extension_Path.join(format!("package.nls.{Locale}.json")));
	}

	Extension_Bundle_Plan { Use_Generated, Default_Path, Overlay_Paths }
}

/// Flatten one installed NLS bundle object into `key -> message`; a non-object
/// is refused.
pub fn Flatten_Bundle(Value:&Value) -> Option<Map<String, Value>> {

	if !Value.is_object() {
		return None;
	}

	Some(Hosted::ExtensionManifest::Messages(Value))
}

/// Assemble one extension's runtime message table from the generated default
/// rows (for a built-in) or the installed default bundle, overlaid with the
/// localized bundles in least-specific-first order. Returns `None` when no
/// bundle loaded.
pub fn Assemble_Extension_Messages(
	Directory:&str,

	Builtin:bool,

	Default:Option<Map<String, Value>>,

	Overlays:&[Map<String, Value>],
) -> Option<Map<String, Value>> {

	let mut Resolved = Map::new();

	let mut Loaded_Any = false;

	if Builtin {
		for Row in PackageBundles::ROWS
			.iter()
			.filter(|Row| Row.Extension == Directory && Row.Locale == "default")

		{
			Resolved.insert(
				Row.Key.to_string(),

				Value::String(Row.Message.to_string()),
			);

			Loaded_Any = true;
		}
	}

	if !Loaded_Any {
		if let Some(Default) = Default {
			for (Key, Value) in Default {
				Resolved.insert(Key, Value);
			}

			Loaded_Any = true;
		}
	}

	for Overlay in Overlays {
		for (Key, Value) in Overlay {
			Resolved.insert(Key.clone(), Value.clone());
		}

		Loaded_Any = true;
	}

	match Loaded_Any {
		true => Some(Resolved),

		false => None,
	}
}

/// Resolve `%key%` placeholders in one manifest value and return the replaced
/// and unresolved counts.
pub fn Resolve_Manifest(
	Value:&mut Value,

	Messages:&Map<String, Value>,
) -> (u32, u32) {

	let mut Replaced = 0u32;

	let mut Unresolved = 0u32;

	Hosted::ExtensionManifest::ResolveCounted(
		Value,

		Messages,

		&mut Replaced,

		&mut Unresolved,
	);

	(Replaced, Unresolved)
}

/// Normalize raw locale candidates into the preferred display locales, most
/// specific first.
pub fn Preferred_Locales(Candidates:&[String]) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for Raw in Candidates {
		let Normalized = Raw
			.trim()
			.trim_end_matches(".UTF-8")
			.trim_end_matches(".utf-8")
			.to_lowercase()
			.replace('_', "-");

		let Locale = Normalized.split('.').next().unwrap_or("").to_string();

		if Locale.is_empty()

			|| Locale == "c"
			|| Locale == "posix"
			|| Locale == "en"
			|| Locale.starts_with("en-")

		{
			continue;
		}

		if !Out.contains(&Locale) {
			Out.push(Locale.clone());
		}

		if let Some((Language, _)) = Locale.split_once('-') {
			let Language = Language.to_string();

			if !Language.is_empty() && !Out.contains(&Language) {
				Out.push(Language);
			}
		}
	}

	Out
}

/// Substitute `{0}`, `{1}`, ... in `Template` with `Args` in one pass.
///
/// Only a `{` ... `}` group whose interior is entirely ASCII digits and names
/// an in-range argument is replaced; every other brace sequence (including
/// `{10}` when only two args exist) is left verbatim. Replaced argument text is
/// appended directly and never rescanned, so an argument containing `{1}` does
/// not get expanded by a later argument.
pub fn Substitute_Arguments(Template:&str, Args:&[String]) -> String {

	let mut Result = String::with_capacity(Template.len());

	let mut Index = 0;

	while Index < Template.len() {
		let Rest = &Template[Index..];

		let Some(Character) = Rest.chars().next() else {
			break;
		};

		if Character == '{' {
			if let Some(End) = Rest.find('}') {
				let Inner = &Rest[1..End];

				if !Inner.is_empty()

					&& Inner.bytes().all(|Byte| Byte.is_ascii_digit())

				{
					if let Ok(Position) = Inner.parse::<usize>() {
						if let Some(Argument) = Args.get(Position) {
							Result.push_str(Argument);

							Index += End + 1;

							continue;
						}
					}
				}
			}
		}

		Result.push(Character);

		Index += Character.len_utf8();
	}

	Result
}

/// The localized extension `l10n` bundle path for one locale.
pub fn Localization_Localized_Bundle_Path(
	Extension_Path:&Path,

	Locale:&str,
) -> PathBuf {

	Extension_Path.join("l10n").join(format!("bundle.l10n.{Locale}.json"))
}

/// The default extension `l10n` bundle path.
pub fn Localization_Default_Bundle_Path(Extension_Path:&Path) -> PathBuf {

	Extension_Path.join("l10n").join("bundle.l10n.json")
}

/// The extension `l10n` bundle candidates: the locale-specific file first, then
/// the default bundle.
pub fn Localization_Bundle_Paths(
	Extension_Path:&Path,

	Locale:&str,
) -> [PathBuf; 2] {

	[
		Localization_Localized_Bundle_Path(Extension_Path, Locale),

		Localization_Default_Bundle_Path(Extension_Path),
	]
}

/// Human-readable label for a locale identifier; unknown identifiers label as
/// themselves. The aliases and labels are the generated typed projection
/// `Generated::NLS::Locales::LOCALE_LABELS`, derived by `Maintain Tools NLS`
/// from the upstream `build/lib/i18n.ts` registry and the authored
/// `Common::Localization::LocaleLabels` rows.
pub fn Locale_Label(ID:&str) -> String {

	match crate::Generated::NLS::Locales::Find_Locale_Label(ID) {
		Some(Label) => Label.to_string(),

		None => ID.to_string(),
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	fn Messages(Pairs:&[(&str, &str)]) -> Map<String, Value> {
		Pairs
			.iter()
			.map(|(Key, Value)| {
				((*Key).to_string(), Value::String((*Value).to_string()))
			})
			.collect()
	}

	#[test]
	fn Generated_Bundle_Covers_Builtin_Without_Installed_Read() {
		assert!(Has_Generated_Bundle("bat"));

		assert!(!Has_Generated_Bundle("ms-vscode.js-debug"));

		let Plan = Plan_Extension_Bundles(
			"bat",

			Path::new("extensions/bat"),

			true,

			&["zh-cn".to_string(), "zh".to_string()],
		);

		assert!(Plan.Use_Generated);

		assert!(Plan.Default_Path.is_none());

		assert_eq!(
			Plan.Overlay_Paths,

			vec![
				PathBuf::from("extensions/bat/package.nls.zh.json"),

				PathBuf::from("extensions/bat/package.nls.zh-cn.json"),
			]
		);

		let Assembled = Assemble_Extension_Messages("bat", true, None, &[])
			.expect("generated bundle");

		assert_eq!(
			Assembled.get("displayName").and_then(Value::as_str),

			Some("Windows Bat Language Basics")
		);

		assert!(
			Assembled
				.get("description")
				.and_then(Value::as_str)
				.unwrap_or("")
				.contains("Windows batch files")
		);
	}

	#[test]
	fn User_Extension_With_Generated_Name_Keeps_Installed_Default() {
		let Plan =
			Plan_Extension_Bundles("bat", Path::new("user/bat"), false, &[]);

		assert!(!Plan.Use_Generated);

		assert_eq!(
			Plan.Default_Path,

			Some(PathBuf::from("user/bat/package.nls.json"))
		);

		let Assembled = Assemble_Extension_Messages(
			"bat",

			false,

			Some(Messages(&[("displayName", "My Bat")])),

			&[],
		)
		.expect("installed bundle");

		assert_eq!(
			Assembled.get("displayName").and_then(Value::as_str),

			Some("My Bat")
		);
	}

	#[test]
	fn Builtin_Without_Generated_Bundle_Keeps_Installed_Default() {
		let Plan = Plan_Extension_Bundles(
			"ms-vscode.js-debug",

			Path::new("extensions/ms-vscode.js-debug"),

			true,

			&[],
		);

		assert!(!Plan.Use_Generated);

		assert_eq!(
			Plan.Default_Path,

			Some(PathBuf::from(
				"extensions/ms-vscode.js-debug/package.nls.json"
			))
		);

		let Assembled = Assemble_Extension_Messages(
			"ms-vscode.js-debug",

			true,

			Some(Messages(&[("displayName", "JavaScript Debugger")])),

			&[],
		)
		.expect("installed bundle");

		assert_eq!(
			Assembled.get("displayName").and_then(Value::as_str),

			Some("JavaScript Debugger")
		);
	}

	#[test]
	fn Generated_Default_Overlays_Localized_Bundles_Least_Specific_First() {
		let Assembled = Assemble_Extension_Messages(
			"bat",

			true,

			None,

			&[
				Messages(&[("displayName", "Fledermaus")]),

				Messages(&[("displayName", "Fledermaus zh-cn")]),
			],
		)
		.expect("generated bundle with overlays");

		assert_eq!(
			Assembled.get("displayName").and_then(Value::as_str),

			Some("Fledermaus zh-cn")
		);

		assert!(
			Assembled
				.get("description")
				.and_then(Value::as_str)
				.unwrap_or("")
				.contains("Windows batch files")
		);
	}

	#[test]
	fn Missing_Bundles_Yield_None_So_Placeholders_Stay_Literal() {
		assert_eq!(
			Assemble_Extension_Messages("user-only", false, None, &[]),

			None
		);

		assert_eq!(
			Assemble_Extension_Messages("user-only", true, None, &[]),

			None
		);
	}

	#[test]
	fn Flatten_Bundle_Keeps_Message_Only_And_Refuses_Non_Objects() {
		let Flat = Flatten_Bundle(&json!({
			"commented": { "comment": "note", "message": "Commented" },
			"number": 7,
			"plain": "Plain",
			"withoutMessage": { "comment": "ignored" }
		}))
		.expect("object bundle");

		assert_eq!(Flat.get("plain").and_then(Value::as_str), Some("Plain"));

		assert_eq!(
			Flat.get("commented").and_then(Value::as_str),

			Some("Commented")
		);

		assert!(!Flat.contains_key("number"));

		assert!(!Flat.contains_key("withoutMessage"));

		assert_eq!(Flatten_Bundle(&json!(["not", "object"])), None);
	}

	#[test]
	fn Typed_Message_Keys_Resolve_Generated_Messages() {
		let DisplayName =
			PackageBundles::Find_Message_Key("displayName").expect("typed key");

		assert_eq!(DisplayName.As_Str(), "displayName");

		assert_eq!(
			Generated_Default_Message("bat", DisplayName),

			Some("Windows Bat Language Basics")
		);

		assert_eq!(
			Generated_Package_Message("bat", "default", DisplayName),

			Some("Windows Bat Language Basics")
		);

		assert_eq!(Generated_Package_Message("bat", "de", DisplayName), None);

		assert_eq!(PackageBundles::Find_Message_Key("no.such.key"), None);
	}

	#[test]
	fn Resolve_Manifest_Replaces_Whole_String_Placeholders_And_Counts() {
		let mut Manifest = json!({
			"array": ["%displayName%", 5],
			"description": "prefix %displayName%",
			"displayName": "%displayName%",
			"nested": { "title": "%missing%" }
		});

		let Messages = Messages(&[("displayName", "Windows Bat")]);

		let (Replaced, Unresolved) = Resolve_Manifest(&mut Manifest, &Messages);

		assert_eq!((Replaced, Unresolved), (2, 1));

		assert_eq!(
			Manifest.get("displayName").and_then(Value::as_str),

			Some("Windows Bat")
		);

		assert_eq!(
			Manifest.get("description").and_then(Value::as_str),

			Some("prefix %displayName%")
		);

		assert_eq!(
			Manifest.pointer("/nested/title").and_then(Value::as_str),

			Some("%missing%")
		);

		assert_eq!(
			Manifest.pointer("/array/0").and_then(Value::as_str),

			Some("Windows Bat")
		);

		assert_eq!(
			Manifest.pointer("/array/1").and_then(Value::as_i64),

			Some(5)
		);
	}

	#[test]
	fn Preferred_Locales_Normalizes_Filters_And_Adds_Language_Subtags() {
		let Candidates:Vec<String> = [
			"de_DE.UTF-8",

			"zh_CN.UTF-8",

			"en_US",

			"C",

			"pt_BR",

			"de_DE.UTF-8",

			"POSIX",

			"",

			"zh_Hant_TW.UTF-8",
		]
		.iter()
		.map(|Each| Each.to_string())
		.collect();

		assert_eq!(
			Preferred_Locales(&Candidates),

			vec![
				"de-de".to_string(),

				"de".to_string(),

				"zh-cn".to_string(),

				"zh".to_string(),

				"pt-br".to_string(),

				"pt".to_string(),

				"zh-hant-tw".to_string(),
			]
		);
	}

	#[test]
	fn Substitute_Arguments_Replaces_In_Range_Positional_Arguments_Once() {
		let Args = vec!["A".to_string(), "B".to_string()];

		assert_eq!(
			Substitute_Arguments("Hello {0} and {1} {2} {x} {10}", &Args),

			"Hello A and B {2} {x} {10}"
		);

		let Nested = vec!["{1}".to_string(), "B".to_string()];

		assert_eq!(Substitute_Arguments("{0} {1}", &Nested), "{1} B");
	}

	#[test]
	fn Localization_Bundle_Paths_Prefer_Localized_Then_Default() {
		let Extension = Path::new("extensions/demo");

		assert_eq!(
			Localization_Localized_Bundle_Path(Extension, "de"),

			PathBuf::from("extensions/demo/l10n/bundle.l10n.de.json")
		);

		assert_eq!(
			Localization_Default_Bundle_Path(Extension),

			PathBuf::from("extensions/demo/l10n/bundle.l10n.json")
		);

		assert_eq!(
			Localization_Bundle_Paths(Extension, "de"),

			[
				PathBuf::from("extensions/demo/l10n/bundle.l10n.de.json"),

				PathBuf::from("extensions/demo/l10n/bundle.l10n.json"),
			]
		);
	}

	#[test]
	fn Locale_Label_Uses_Generated_Aliases_And_Echoes_Unknown() {
		assert_eq!(Locale_Label("de"), "Deutsch");

		assert_eq!(Locale_Label("PT-BR"), "Português (Brasil)");

		assert_eq!(Locale_Label("hi"), "हिन्दी");

		assert_eq!(Locale_Label("vi"), "Tiếng Việt");

		assert_eq!(Locale_Label("xx-unknown"), "xx-unknown");
	}
}

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::Generated::NLS::PackageBundles;

/// Re-export of the generated typed message key.
pub use crate::Generated::NLS::PackageBundles::Message_Key;
