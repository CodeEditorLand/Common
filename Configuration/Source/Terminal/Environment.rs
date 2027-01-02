//! # Common::Terminal::Environment: the one terminal environment-merge owner
//!
//! ## Contract
//!
//! - `Row`: one terminal environment fact: `Key`, `Symbol`, `Value`, `Kind`
//!   (`StripPrefix`, `Set`, `Dynamic` or `Gate`), `Layer` (`Inherited`,
//!   `Identity`, `Collection`, `Normalize`, `TerminalType`, `ShellIntegration`,
//!   `Nonce`, `Launch`), `Platform`, whether Land implements it (`Implemented`)
//!   and the upstream citation.
//! - `Merge(Platform, Inherited, ApplyCollection, Integration, Nonce,
//!   Overrides)`: applies the layers in upstream/Land order:
//!   1. inherited variables, dropping `VSCODE_*` and `ELECTRON_*`;
//!   2. terminal identity keys (`TERM_PROGRAM=vscode`, `COLORTERM=truecolor`);
//!   3. the caller's extension collection closure;
//!   4. case-fold normalization on Windows in sorted order;
//!   5. `TERM=xterm-256color` on Unix;
//!   6. shell-integration environment entries;
//!   7. `VSCODE_NONCE`;
//!   8. launch overrides (set, or remove and report in `Merged::Removed`).
//! - `Set` / `Remove`: case-insensitive on Windows, exact elsewhere; the only
//!   environment-map mutation primitives.
//! - `IsInternalKey`: true for keys starting with a `StripPrefix` row
//!   (`VSCODE_`/`ELECTRON_`).
//!
//! ## Limits
//!
//! - `Merge` does not touch the child command: the caller applies
//!   `Merged::Environment` in sorted order and calls `env_remove` for
//!   `Merged::Removed`.
//! - The upstream-only rows (`VSCODE_INJECTION`, `VSCODE_SHELL_ENV_REPORTING`,
//!   `VSCODE_STABLE`, `VSCODE_SHELL_LOGIN`, `VSCODE_A11Y_MODE`,
//!   `VSCODE_PATH_PREFIX`, `USER_ZDOTDIR`, `TERM_PROGRAM_VERSION`, `LANG`) are
//!   recorded facts, not applied by Land's merge.

/// One terminal environment fact.
#[derive(Clone, Copy, Debug)]
pub struct Row {
	/// Environment key or key prefix.
	pub Key: &'static str,

	/// Generated Rust constant suffix (`Environment_<Symbol>`).
	pub Symbol: &'static str,

	/// Fixed value (`Set` rows), placeholder (`Dynamic`), or empty
	/// (`StripPrefix`/`Gate`).
	pub Value: &'static str,

	/// Row kind.
	pub Kind: Kind,

	/// Merge layer.
	pub Layer: Layer,

	/// Platform the row applies to.
	pub Platform: super::Platform::TerminalPlatformEnumType,

	/// Whether Land's merge applies the row.
	pub Implemented: bool,

	/// Upstream or Land citation.
	pub Upstream: &'static str,
}

/// Environment row kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	/// Drop inherited keys with this prefix.
	StripPrefix,

	/// Set the key to `Value`.
	Set,

	/// Value supplied by the caller (`<nonce>`, `<temp>`, ...).
	Dynamic,

	/// Feature gate read by a caller (not merged into the child environment).
	Gate,
}

/// Merge layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
	/// Inherited process environment.
	Inherited,

	/// Terminal identity keys.
	Identity,

	/// Extension environment-variable collections.
	Collection,

	/// Case-fold normalization.
	Normalize,

	/// Terminal type (`TERM`).
	TerminalType,

	/// Shell integration injection.
	ShellIntegration,

	/// Shell integration nonce.
	Nonce,

	/// Per-launch overrides.
	Launch,
}

/// The merged environment and the launch keys removed from the child command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merged {
	/// Final merged environment map.
	pub Environment: BBTreeMap<String, String>,

	/// Launch override keys whose value was `None`; the caller must call
	/// `env_remove` for each.
	pub Removed: Vec<String>,
}

/// Merges every terminal environment layer in order.
pub fn Merge<Collection>(
	Host: super::Platform::TerminalPlatformEnumType,

	Inherited: impl IntoIterator<Item = (String, String)>,

	ApplyCollection: Collection,

	Integration: &[(String, String)],

	Nonce: &str,

	Overrides: Option<&BBTreeMap<String, Option<String>>>,
) -> Merged
where
	Collection: FnOnce(&mut BBTreeMap<String, String>), {
	let mut Map: BBTreeMap<String, String> = BBTreeMap::new();

	for (Key, Value) in Inherited {
		if !IsInternalKey(&Key) {
			Set(Host, &mut Map, &Key, &Value);
		}
	}

	ApplyLayer(Host, &mut Map, Layer::Identity);

	ApplyCollection(&mut Map);

	let mut Folded: BBTreeMap<String, String> = BBTreeMap::new();

	for (Key, Value) in &Map {
		Set(Host, &mut Folded, Key, Value);
	}

	let mut Map = Folded;

	ApplyLayer(Host, &mut Map, Layer::TerminalType);

	for (Key, Value) in Integration {
		Set(Host, &mut Map, Key, Value);
	}

	if let Some(Row) =
		super::Table::Environment::EnvironmentOfSymbol::Fn("VSCodeNonce")
	{
		Set(Host, &mut Map, Row.Key, Nonce);
	}

	let mut Removed: Vec<String> = Vec::new();

	if let Some(Overrides) = Overrides {
		for (Key, Value) in Overrides {
			match Value {
				Some(Value) => {
					Set(Host, &mut Map, Key, Value);
				},

				_ => {
					Remove(Host, &mut Map, Key);

					Removed.push(Key.clone());
				},
			}
		}
	}

	Merged { Environment: Map, Removed }
}

/// Applies the `Set` rows of `Layer` that match `Host`.
fn ApplyLayer(
	Host: super::Platform::TerminalPlatformEnumType,

	Map: &mut BBTreeMap<String, String>,

	Layer: Layer,
) {
	for Each in super::Table::Environment::Rows::Const {
		if Each.Layer == Layer
			&& Each.Kind == Kind::Set
			&& super::Platform::MatchesFor(Host, Each.Platform)
		{
			Set(Host, Map, Each.Key, Each.Value);
		}
	}
}

/// Inserts `Key`=`Value`, replacing a case-variant on Windows.
pub fn Set(
	Host: super::Platform::TerminalPlatformEnumType,

	Environment: &mut BBTreeMap<String, String>,

	Key: &str,

	Value: &str,
) {
	Remove(Host, Environment, Key);

	Environment.insert(Key.to_string(), Value.to_string());
}

/// Removes `Key`, matching names ASCII-case-insensitively on Windows.
pub fn Remove(
	Host: super::Platform::TerminalPlatformEnumType,

	Environment: &mut BBTreeMap<String, String>,

	Key: &str,
) {
	if Host == super::Platform::TerminalPlatformEnumType::Windows {
		Environment.retain(|Existing, _| !Existing.eq_ignore_ascii_case(Key));
	} else {
		Environment.remove(Key);
	}
}

/// Whether `Key` starts with a stripped internal prefix.
pub fn IsInternalKey(Key: &str) -> bool {
	super::Table::Environment::Rows::Const
		.iter()
		.any(|Each| Each.Kind == Kind::StripPrefix && Key.starts_with(Each.Key))
}

use bbtree::unsync::BBTreeMap;
