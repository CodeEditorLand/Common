//! # ObjectOwnership: generated per-object ownership family constants
//!
//! Projected from `Common::ObjectOwnership::Table` by `Maintain Codegen ObjectOwnership`;
//! consume through `Common::Generated::ObjectOwnership`. Do not edit by hand.

/// `status-item` owned by Mountain/StatusBarProvider + Sky/InstallStatusbar (stock renderer owns native entries); registration Upsert; disposal Explicit; DOM prefix `status.`.
pub const StatusItem:&str = "status-item";

/// `scm-provider` owned by Stock renderer MainThreadSCM + git extension provider; registration Exclusive; disposal SessionScope; DOM prefix `scm`.
pub const SCMProvider:&str = "scm-provider";

/// `command` owned by Common/Rest ContributionRegistry + Mountain Command/Registry; registration Exclusive; disposal OwnerScope; DOM prefix `command.`.
pub const Command:&str = "command";

/// `webview` owned by Mountain/WebviewProvider + WebviewState; registration Exclusive; disposal Explicit; DOM prefix `webview-`.
pub const Webview:&str = "webview";

/// `terminal` owned by Mountain/TerminalProvider + Terminals TerminalState; registration Exclusive; disposal Explicit; DOM prefix `terminal-`.
pub const Terminal:&str = "terminal";

/// `test` owned by Mountain/TestProvider + MainThread.Testing; registration Exclusive; disposal Explicit; DOM prefix `test-`.
pub const Test:&str = "test";

/// `debug` owned by Mountain/DebugState + DebugProvider; registration Exclusive; disposal Explicit; DOM prefix `debug-`.
pub const Debug:&str = "debug";

/// `language-provider` owned by Mountain/ExtensionState ProviderRegistration + LanguageFeatureProvider; registration Exclusive; disposal OwnerScope; DOM prefix `language-`.
pub const LanguageProvider:&str = "language-provider";

/// Number of object-ownership family rows.
pub const Count:usize = 8;
