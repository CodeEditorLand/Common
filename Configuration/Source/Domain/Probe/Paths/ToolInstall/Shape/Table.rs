//! # Probe::ToolInstall::Shape::Table: Every hand-authored tool install root, in probe order per tool

/// Every hand-authored tool install root, in probe order per tool.
pub const Const:&[super::Root::Struct] = &[
	// Homebrew: Apple Silicon, Intel macOS, Linuxbrew.
	super::Root::Struct {

		Tool:super::super::Environment::Homebrew::Const,

		Kind:super::Kind::Enum::Absolute,

		Path:"/opt/homebrew/bin",
	},

	super::Root::Struct {

		Tool:super::super::Environment::Homebrew::Const,

		Kind:super::Kind::Enum::Absolute,

		Path:"/usr/local/bin",
	},

	super::Root::Struct {

		Tool:super::super::Environment::Homebrew::Const,

		Kind:super::Kind::Enum::Absolute,

		Path:"/home/linuxbrew/.linuxbrew/bin",
	},

	// fnm: active multishell, then the current shims under home.
	super::Root::Struct {

		Tool:super::super::Environment::Fnm::Const,

		Kind:super::Kind::Enum::EnvDir {
			Env:"FNM_MULTISHELL_PATH",

			HomeFallback:None,
		},

		Path:"bin",
	},

	super::Root::Struct {

		Tool:super::super::Environment::Fnm::Const,

		Kind:super::Kind::Enum::HomeRelative,

		Path:".local/share/fnm/current/bin",
	},

	super::Root::Struct {

		Tool:super::super::Environment::Fnm::Const,

		Kind:super::Kind::Enum::HomeRelative,

		Path:"Library/Caches/fnm_multishells/current/bin",
	},

	// Volta: VOLTA_HOME or $HOME/.volta, then bin.
	super::Root::Struct {

		Tool:super::super::Environment::Volta::Const,

		Kind:super::Kind::Enum::EnvDir {
			Env:"VOLTA_HOME",

			HomeFallback:Some(".volta"),
		},

		Path:"bin",
	},

	// asdf: ASDF_DATA_DIR or $HOME/.asdf, then shims.
	super::Root::Struct {

		Tool:super::super::Environment::Asdf::Const,

		Kind:super::Kind::Enum::EnvDir {
			Env:"ASDF_DATA_DIR",

			HomeFallback:Some(".asdf"),
		},

		Path:"shims",
	},

	// nvm: active NVM_BIN directory, then NVM_DIR (or $HOME/.nvm)
	// versions/node.
	super::Root::Struct {

		Tool:super::super::Environment::Nvm::Const,

		Kind:super::Kind::Enum::EnvDir { Env:"NVM_BIN", HomeFallback:None },

		Path:"",
	},

	super::Root::Struct {

		Tool:super::super::Environment::NvmVersions::Const,

		Kind:super::Kind::Enum::EnvDir {
			Env:"NVM_DIR",

			HomeFallback:Some(".nvm"),
		},

		Path:"versions/node",
	},

	// Shipped: Tauri resource layout, then the sibling layout beside the
	// executable, then the Tauri externalBin sidecar.
	super::Root::Struct {

		Tool:super::super::Environment::Shipped::Const,

		Kind:super::Kind::Enum::ResourceRelative,

		Path:"Node/bin/node",
	},

	super::Root::Struct {

		Tool:super::super::Environment::Shipped::Const,

		Kind:super::Kind::Enum::ResourceRelative,

		Path:"Node/node.exe",
	},

	super::Root::Struct {

		Tool:super::super::Environment::Shipped::Const,

		Kind:super::Kind::Enum::ExecutableRelative,

		Path:"node",
	},

	super::Root::Struct {

		Tool:super::super::Environment::Shipped::Const,

		Kind:super::Kind::Enum::ExecutableRelative,

		Path:"node.exe",
	},
];

use std::path::PathBuf;
