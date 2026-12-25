//! # Library::Services::Surface: surface-facing service contracts

/// Status bar entry provider for custom status bar items.
pub mod StatusBar;

/// Terminal creation and lifecycle management service.
pub mod Terminal;

/// Tree view provider for sidebar tree data sources.
pub mod TreeView;

/// URI handler and external-URI-opener contract.
pub mod URIHandler;

/// User interface dialogs, messages, quick pick, and input box.
pub mod UserInterface;

/// Webview creation and lifecycle management service.
pub mod Webview;

/// Window, editor-tab, tab-group and terminal-surface contract.
pub mod Window;
