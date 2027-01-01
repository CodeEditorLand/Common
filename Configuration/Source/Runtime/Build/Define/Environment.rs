//! # Build::Define::Environment: snapshot only the process variables the define resolvers inspect
//!
//! ## Contract
//!
//! - `Fn() -> BBTreeMap<String, String>`: the process environment reduced to
//!   the keys `Table::Const` and the `Dev` / `Build` derivations read.
//! - `MUST` derive the `Env` keys from `Table::Const`'s `Env` column, so a new
//!   define row is picked up without editing this module.
//!
//! ## Limits
//!
//! - Reads the process environment once per call; it does not cache, because
//!   the Rest build CLI passes caller overrides (for example `Increment`) by
//!   mutating the returned map.

/// Snapshot only the process variables the define table and its resolvers read.
///
/// `Table::Const` owns the `Env` column; `Dev::Provider::Resolve`,
/// `Dev::Tracking::Track` and `Increment::Resolve` add the fixed keys below.
/// Reading this derived key set instead of `std::env::vars().collect()` keeps
/// the Rest build CLI from cloning the whole process environment.
pub fn Fn() -> BBTreeMap<String, String> {

	let mut Env = BBTreeMap::new();

	for Key in Keys() {
		Copy_Key(&mut Env, Key);
	}

	Env
}

/// The process variables the define resolvers inspect: the `Env` column of
/// `Table::Const` plus the fixed keys `Dev::Provider::Resolve`,
/// `Dev::Tracking::Track` and `Increment::Resolve` read directly.
///
/// Cache fingerprints that depend on the resolved defines derive their key
/// list from this function, so a new define row cannot leave a build cache
/// stale.
pub fn Keys() -> Vec<&'static str> {

	let mut Keys:Vec<&'static str> = Vec::new();

	for &(_, EnvName, ..) in super::Table::Const {
		if !Keys.contains(&EnvName) {
			Keys.push(EnvName);
		}
	}

	for Key in [
		"__DEV__",

		"__TRACK_DISPOSABLES__",

		"__INCREMENT__",

		"Increment",

		"TAURI_ENV_DEBUG",
	] {
		if !Keys.contains(&Key) {
			Keys.push(Key);
		}
	}

	Keys
}

fn Copy_Key(Env:&mut BBTreeMap<String, String>, Key:&str) {

	if let Some(Value) = Hosted::Environment::Read::String(Key) {
		Env.insert(Key.to_string(), Value);
	}
}

use bbtree::unsync::BBTreeMap;
