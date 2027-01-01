//! # Probe::Ignore::Scan: Default exclude-name patterns for the directory scanner

/// Default exclude-name patterns for the directory scanner.
pub const Const:&[&str] = &[
	"node_modules",

	"target",

	".git",

	".svn",

	".hg",

	".bzr",

	"dist",

	"build",

	".next",

	".nuxt",

	"__pycache__",

	"*.pyc",

	".venv",

	"venv",

	"env",

	".env",

	".idea",

	".vscode",

	".DS_Store",

	"Thumbs.db",
];
