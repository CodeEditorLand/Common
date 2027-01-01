//! # Probe::Ignore::Watch: Default ignored-path substrings for the file watcher

/// Default ignored-path substrings for the file watcher.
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

	"*.swp",

	"*.tmp",
];
