//! # Library::Services: surface-facing service contracts

/// Surface-facing service contracts (`StatusBar`, `Terminal`, `TreeView`,
/// `URIHandler`, `UserInterface`, `Webview`, `Window`).
pub mod Surface;

/// Testing service contracts (`Testing`).
pub mod Quality;

/// Workspace-facing service contracts (`SourceControlManagement`, `Storage`,
/// `Synchronization`, `Tasks`, `Workspace`).
pub mod Project;

pub use Project::{

	SourceControlManagement,

	Storage,

	Synchronization,

	Tasks,

	Workspace,
};

pub use Quality::Testing;

pub use Surface::{

	StatusBar,

	Terminal,

	TreeView,

	URIHandler,

	UserInterface,

	Webview,

	Window,
};
