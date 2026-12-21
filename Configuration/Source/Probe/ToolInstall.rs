//! # Common::Probe::ToolInstall: the tool install-root table
//!
//! ## Contract
//!
//! - `Table:&[Root]`: every hand-authored tool install root, keyed by `Tool`
//!   and classified by `Kind` (`Absolute`, `HomeRelative`, `EnvDir` with env
//!   var name and `$HOME` fallback, `ResourceRelative`, `ExecutableRelative`).
//! - `Rows(Tool) -> impl Iterator<Item=&'static Root>`: the rows for one tool
//!   in probe order; `FirstDir(Tool)` resolves the first row to a directory.
//! - `Dir(Row) -> Option<PathBuf>`: resolves a directory row, preferring the
//!   env var for `EnvDir` rows and falling back to `$HOME` + fallback name.
//! - `ShippedResource(Name)` / `ShippedSidecar(Name)`: the platform-selected
//!   bundled relative path and sidecar filename for a Node executable name.
//! - `MUST` each `Try*.rs` probe read its rows here, never re-list a path or
//!   env var name (mechanism: `Rows` iterates `Table`).
//!
//! ## Limits
//!
//! - Does not check existence, executability or versions; probes do that.
//! - Does not order probes across tools; `ResolveUncached` owns the ladder.
//!
//! Because: Mountain's NodeResolver carried these literals by hand; one table
//! keeps every Element's copy from drifting.

use std::path::PathBuf;

/// `$HOME` env var name used by `HomeRelative` and `EnvDir` fallbacks.
pub const HomeEnv:&str = "HOME";

/// Tool key for the Homebrew probe rows.
pub const Homebrew:&str = "homebrew";

/// Tool key for the fnm probe rows.
pub const Fnm:&str = "fnm";

/// Tool key for the Volta probe rows.
pub const Volta:&str = "volta";

/// Tool key for the asdf probe rows.
pub const Asdf:&str = "asdf";

/// Tool key for nvm's active `NVM_BIN` row.
pub const Nvm:&str = "nvm";

/// Tool key for nvm's `versions/node` parent row.
pub const NvmVersions:&str = "nvm-versions";

/// Tool key for the shipped/bundled Node probe rows.
pub const Shipped:&str = "shipped";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// How a row's `Path` is anchored.
pub enum Kind {
	/// `Path` is an absolute directory.
	Absolute,

	/// `Path` is joined to `$HOME`.
	HomeRelative,

	/// Root comes from `Env` when set, else `$HOME` + `HomeFallback`; `Path` is
	/// a suffix joined to that root (empty for the root itself).
	EnvDir {
		/// Environment variable naming the root.
		Env:&'static str,

		/// Home-relative fallback when `Env` is unset, or `None` for no
		/// fallback.
		HomeFallback:Option<&'static str>,
	},

	/// `Path` is relative to Tauri's resource directory.
	ResourceRelative,

	/// `Path` is relative to the executable's directory.
	ExecutableRelative,
}

#[derive(Debug)]
/// One tool install root row.
pub struct Root {
	/// Tool key the row belongs to.
	pub Tool:&'static str,

	/// How `Path` is anchored.
	pub Kind:Kind,

	/// Absolute path, home-relative path, env-root suffix or base-relative
	/// path, depending on `Kind`.
	pub Path:&'static str,
}

/// Every hand-authored tool install root, in probe order per tool.
pub const Table:&[Root] = &[
	// Homebrew: Apple Silicon, Intel macOS, Linuxbrew.
	Root { Tool:Homebrew, Kind:Kind::Absolute, Path:"/opt/homebrew/bin" },
	Root { Tool:Homebrew, Kind:Kind::Absolute, Path:"/usr/local/bin" },
	Root {
		Tool:Homebrew,

		Kind:Kind::Absolute,

		Path:"/home/linuxbrew/.linuxbrew/bin",
	},
	// fnm: active multishell, then the current shims under home.
	Root {
		Tool:Fnm,

		Kind:Kind::EnvDir { Env:"FNM_MULTISHELL_PATH", HomeFallback:None },

		Path:"bin",
	},
	Root {
		Tool:Fnm,

		Kind:Kind::HomeRelative,

		Path:".local/share/fnm/current/bin",
	},
	Root {
		Tool:Fnm,

		Kind:Kind::HomeRelative,

		Path:"Library/Caches/fnm_multishells/current/bin",
	},
	// Volta: VOLTA_HOME or $HOME/.volta, then bin.
	Root {
		Tool:Volta,

		Kind:Kind::EnvDir { Env:"VOLTA_HOME", HomeFallback:Some(".volta") },

		Path:"bin",
	},
	// asdf: ASDF_DATA_DIR or $HOME/.asdf, then shims.
	Root {
		Tool:Asdf,

		Kind:Kind::EnvDir { Env:"ASDF_DATA_DIR", HomeFallback:Some(".asdf") },

		Path:"shims",
	},
	// nvm: active NVM_BIN directory, then NVM_DIR (or $HOME/.nvm)
	// versions/node.
	Root {
		Tool:Nvm,

		Kind:Kind::EnvDir { Env:"NVM_BIN", HomeFallback:None },

		Path:"",
	},
	Root {
		Tool:NvmVersions,

		Kind:Kind::EnvDir { Env:"NVM_DIR", HomeFallback:Some(".nvm") },

		Path:"versions/node",
	},
	// Shipped: Tauri resource layout, then the sibling layout beside the
	// executable, then the Tauri externalBin sidecar.
	Root { Tool:Shipped, Kind:Kind::ResourceRelative, Path:"Node/bin/node" },
	Root { Tool:Shipped, Kind:Kind::ResourceRelative, Path:"Node/node.exe" },
	Root { Tool:Shipped, Kind:Kind::ExecutableRelative, Path:"node" },
	Root { Tool:Shipped, Kind:Kind::ExecutableRelative, Path:"node.exe" },
];

/// Rows belonging to `Tool`, in table (probe) order.
pub fn Rows(Tool:&str) -> impl Iterator<Item = &'static Root> {
	Table.iter().filter(move |Row| Row.Tool == Tool)
}

/// Returns `$HOME`, or `None` when unset.
fn Home() -> Option<String> { std::env::var(HomeEnv).ok() }

/// Resolves a directory row (`Absolute`, `HomeRelative`, `EnvDir`) to a
/// `PathBuf`; returns `None` for base-relative rows or a missing `$HOME`.
pub fn Dir(Row:&Root) -> Option<PathBuf> {
	let Resolved = match Row.Kind {
		Kind::Absolute => PathBuf::from(Row.Path),

		Kind::HomeRelative => PathBuf::from(Home()?).join(Row.Path),

		Kind::EnvDir { Env, HomeFallback } => {
			let RootDir = match std::env::var(Env) {
				Ok(Value) => PathBuf::from(Value),

				Err(_) => PathBuf::from(Home()?).join(HomeFallback?),
			};

			if Row.Path.is_empty() { RootDir } else { RootDir.join(Row.Path) }
		},

		Kind::ResourceRelative | Kind::ExecutableRelative => {
			return None;
		},
	};

	Some(Resolved)
}

/// Resolves the first row of `Tool` to a directory.
pub fn FirstDir(Tool:&str) -> Option<PathBuf> {
	Rows(Tool).next().and_then(Dir)
}

/// Returns the bundled relative path for `ExecutableName`.
pub fn ShippedResource(ExecutableName:&str) -> Option<&'static str> {
	Rows(Shipped)
		.find(|Row| {
			Row.Kind == Kind::ResourceRelative
				&& Row.Path.ends_with(ExecutableName)
		})
		.map(|Row| Row.Path)
}

/// Returns the sidecar filename for `ExecutableName`.
pub fn ShippedSidecar(ExecutableName:&str) -> Option<&'static str> {
	Rows(Shipped)
		.find(|Row| {
			Row.Kind == Kind::ExecutableRelative && Row.Path == ExecutableName
		})
		.map(|Row| Row.Path)
}
