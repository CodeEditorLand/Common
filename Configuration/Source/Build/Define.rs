//! # Build::Define: the build-time define vocabulary
//!
//! ## Contract
//!
//! - `Table: &[(&str, &str, &str, &str)]`: the `(Define, Env, Default, Kind)`
//!   rows the JavaScript bundlers share; `Define` is the identifier the bundler
//!   substitutes (`__DEV__`, `import.meta.env.Beam`), `Env` the variable that
//!   supplies the value, `Default` the fallback, `Kind` the derivation.
//! - `Kind` is one of `Dev` (`true` unless `NODE_ENV=production` and not
//!   `TAURI_ENV_DEBUG=true`), `Build` (`DEVELOPMENT-`/`PRODUCTION-` plus
//!   `Increment`) or `Env` (the JSON string of `Env[Env] ?? Default`); the
//!   `ResolveDefines` function in the TypeScript mirror owns those derivations.
//! - Refuses a fourth `Kind`: `DefineKind` in the mirror is the closed union
//!   `Dev | Build | Env` (mechanism: TypeScript type).
//! - `MUST` mirror this table into
//!   `Element/Wind/Source/Configuration/Defines.ts`:
//!   `tests::DefineMirrorAgrees` asserts every row and the row count.
//!
//! ## Limits
//!
//! - Does not derive a value: `ResolveDefines` in Wind's `Defines.ts` does, and
//!   a new kind is a change there first.
//! - Does not run the drift check without a Wind sibling: `DefineMirrorAgrees`
//!   returns early when `../Wind/Source/Configuration/Defines.ts` is absent.
//!
//! Because: `Maintain Codegen Sync` mirrors this table into the TypeScript
//! file the bundlers call, so a bundler never hand-lists a define again.

/// The build-time defines every bundler substitutes, in one table.
pub const Table:&[(&str, &str, &str, &str)] = &[
	// Dev flag and the disposable tracker: dev unless NODE_ENV is production.
	("__DEV__", "NODE_ENV", "production", "Dev"),
	("__TRACK_DISPOSABLES__", "NODE_ENV", "production", "Dev"),
	// The build id the service worker cache names.
	("__INCREMENT__", "NODE_ENV", "production", "Build"),
	// PostHog telemetry keys (`.env.Land.PostHog`).
	("import.meta.env.Authorize", "Authorize", "", "Env"),
	("import.meta.env.Beam", "Beam", "https://eu.i.posthog.com", "Env"),
	("import.meta.env.Report", "Report", "true", "Env"),
	("import.meta.env.Throttle", "Throttle", "5", "Env"),
	("import.meta.env.Buffer", "Buffer", "3000", "Env"),
	("import.meta.env.Batch", "Batch", "20", "Env"),
	("import.meta.env.Replay", "Replay", "false", "Env"),
	("import.meta.env.Ask", "Ask", "false", "Env"),
	("import.meta.env.Brand", "Brand", "", "Env"),
	// Render layer switch (Sky's Electron/BrowserProxy bootstrap).
	("import.meta.env.Render", "Render", "true", "Env"),
	// Telemetry kill switch and OTLP wiring shared with Mountain / Cocoon.
	("import.meta.env.Capture", "Capture", "true", "Env"),
	("import.meta.env.Pipe", "Pipe", "http://127.0.0.1:4318", "Env"),
	("import.meta.env.Emit", "Emit", "true", "Env"),
	("import.meta.env.Trace", "Trace", "all", "Env"),
	// Diagnostic flags (`.env.Land.Diagnostics`).
	("import.meta.env.Smoke", "Smoke", "", "Env"),
	("import.meta.env.Disable", "Disable", "", "Env"),
	("import.meta.env.DisableUIFixes", "DisableUIFixes", "", "Env"),
];

#[cfg(test)]
mod tests {
	use std::path::PathBuf;

	use super::Table;

	/// Guards against drift between `Table` and its TS mirror at
	/// `Element/Wind/Source/Configuration/Defines.ts`. A standalone Common
	/// checkout has no Wind sibling: that is `NotEvaluated`, never agreement.
	#[test]
	fn DefineMirrorAgrees() {
		let At = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/Configuration/Defines.ts");

		let Text = C!(Take_Ok(std::fs::read_to_string(&At), Each, _, {
			println!("NotEvaluated: {} missing", At.display());

			return;
		}));

		for (Define, Env, Default, Kind) in Table {
			let Row = format!(
				"	{{ Define: \"{Define}\", Env: \"{Env}\", Default: \
				 \"{Default}\", Kind: \"{Kind}\" }},\n"
			);

			assert!(
				Text.contains(&Row),
				"define {Define} ({Kind}) missing from Defines.ts"
			);
		}

		let Rows =
			Text.lines().filter(|Line| Line.starts_with("	{ Define: ")).count();

		assert_eq!(Rows, Table.len());
	}
}
