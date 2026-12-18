//! # Build::Define: the build-time define vocabulary
//!
//! ## What this is
//!
//! The esbuild/Vite `define` table the JavaScript bundlers share: Wind's
//! `Configuration/ESBuild/Config/TargetConfig`, Sky's `astro.config` and
//! Cocoon's bootstrap config. Each row is `(Define, Env, Default, Kind)`:
//! `Define` is the identifier the bundler substitutes (`__DEV__`,
//! `import.meta.env.Beam`); `Env` the environment variable that supplies the
//! value; `Default` the fallback when the variable is unset; `Kind` how the
//! value is derived:
//!
//! - `Dev` - `true` unless `NODE_ENV=production` (and not
//!   `TAURI_ENV_DEBUG=true`),
//! - `Build` - the `DEVELOPMENT-…`/`PRODUCTION-…` build id, suffixed with
//!   `Increment` (the Rest tree digest) so two identical builds match,
//! - `Env` - the JSON string of `Env[Env] ?? Default`.
//!
//! `Maintain Codegen Sync` mirrors the table into
//! `Element/Wind/Source/Configuration/Defines.ts` together with the
//! `ResolveDefines` function the bundlers call; a bundler never hand-lists a
//! define again.
//!
//! ## What it refuses
//!
//! - A define kind outside the three: the resolver has no branch for it, so a
//!   new kind is a resolver change first.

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
	use super::Table;

	use std::path::PathBuf;

	/// Guards against drift between `Table` and its TS mirror at
	/// `Element/Wind/Source/Configuration/Defines.ts`. A standalone Common
	/// checkout has no Wind sibling: that is `NotEvaluated`, never agreement.
	#[test]
	fn DefineMirrorAgrees() {
		let At = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/Configuration/Defines.ts");

		let Text = match std::fs::read_to_string(&At) {
			Ok(Each) => Each,

			Err(_) => {
				println!("NotEvaluated: {} missing", At.display());

				return;
			},
		};

		for (Define, Env, Default, Kind) in Table {
			let Row = format!(
				"	{{ Define: \"{Define}\", Env: \"{Env}\", Default: \"{Default}\", Kind: \"{Kind}\" }},\n"
			);

			assert!(
				Text.contains(&Row),
				"define {Define} ({Kind}) missing from Defines.ts"
			);
		}

		let Rows = Text
			.lines()
			.filter(|Line| Line.starts_with("	{ Define: "))
			.count();

		assert_eq!(Rows, Table.len());
	}
}
