//! # Common::Probe::Root: the home-relative application-support roots
//!
//! ## Contract
//!
//! - `Table:&[&str]`: home-relative roots that host Land's per-profile state
//!   (`Library/Application Support`, `.config`, `.local/share`), trusted only
//!   when the path carries a `SegmentPrefix` component.
//! - `Legacy:&str`: the pre-rename home-relative root (`.land`), trusted
//!   unconditionally.
//! - `SegmentPrefix:&str`: the component prefix (`land.editor.`) marking a
//!   directory Land itself provisioned.
//! - `MountainSegment:&str`: the product segment (`mountain`) identifying
//!   Mountain's own provisioned directory under a `SegmentPrefix` name.
//! - `Resolve(Home:&Path, Suffix:&str) -> PathBuf`: resolves a `Table` row,
//!   returning the override environment value when set.
//! - `AppName:&str`: the product directory name (`Land`) appended to a resolved
//!   root when building a per-product path.
//! - `WindowsProgramFiles:&str`: the Windows `Program Files` fallback when the
//!   environment variable is unset.
//! - `MUST` each `Table` row be a home-relative suffix with no leading slash
//!   (mechanism: `Path::join` in `Resolve`).
//!
//! ## Limits
//!
//! - Does not resolve symlinks or check existence; the consumer compares
//!   prefixes.
//! - The `${Lodge}` override and `~/.fcd` root come from elsewhere.
//!
//! Because: `PathSecurity` built the `.land` / Application-Support / XDG root
//! list by hand; one shared table names the decision for every Element.

use std::path::{Path, PathBuf};

/// The product directory name appended to a resolved root.
pub const AppName:&str = "Land";

/// Home-relative root for macOS application support.
pub const MacAppSupport:&str = "Library/Application Support";

/// Home-relative fallback root for XDG config.
pub const XdgConfig:&str = ".config";

/// Home-relative fallback root for XDG data.
pub const XdgData:&str = ".local/share";

/// Environment variable overriding `XdgConfig`.
pub const XdgConfigVariable:&str = "XDG_CONFIG_HOME";

/// Environment variable overriding `XdgData`.
pub const XdgDataVariable:&str = "XDG_DATA_HOME";

/// Home-relative application-support roots gated on a Land segment.
pub const Table:&[&str] = &[MacAppSupport, XdgConfig, XdgData];

/// The legacy pre-rename home-relative root, trusted unconditionally.
pub const Legacy:&str = ".land";

/// The path-segment prefix marking a Land-provisioned profile directory.
pub const SegmentPrefix:&str = "land.editor.";

/// The product segment identifying Mountain's provisioned app-data directory.
pub const MountainSegment:&str = "mountain";

/// The Windows `Program Files` fallback when the environment variable is
/// unset.
pub const WindowsProgramFiles:&str = "C:\\Program Files";

/// Resolve a `Table` row, honouring its environment override when set.
pub fn Resolve(Home:&Path, Suffix:&str) -> PathBuf {
	let Variable = match Suffix {
		XdgConfig => Some(XdgConfigVariable),

		XdgData => Some(XdgDataVariable),

		_ => None,
	};

	match Variable.and_then(|Name| std::env::var(Name).ok()) {
		Some(Value) => PathBuf::from(Value),

		None => Home.join(Suffix),
	}
}
