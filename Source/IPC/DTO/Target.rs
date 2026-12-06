//! # IPC::DTO::Target: the RPC routing target
//!
//! An enum that provides strongly-typed identifiers for every service that can
//! be communicated with across the IPC boundary, mirroring the
//! `MainContext`/`ExtHostContext` pattern from VS Code.
//!
//! Exports: `Enum`.

/// The target service context of one RPC message.
///
/// Used to construct fully qualified RPC method names, ensuring that a message
/// sent from one process is routed to the correct service implementation in the
/// other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {
	// --- For ExtHost -> MainThread calls (Cocoon -> Mountain) ---
	MainThreadCommands,

	MainThreadConfiguration,

	MainThreadDiagnostics,

	MainThreadDocuments,

	MainThreadExtensionEnablement,

	MainThreadFileSystem,

	MainThreadLanguageFeatures,

	MainThreadLanguages,

	MainThreadOutputService,

	MainThreadSecrets,

	MainThreadStorage,

	MainThreadTerminalService,

	MainThreadWindow,

	MainThreadWebviews,

	MainThreadTelemetry,

	MainThreadWorkspace,

	MainThreadStatusBar,

	MainThreadSourceControlManagement,

	MainThreadTesting,

	MainThreadDebugService,

	MainThreadTaskService,

	MainThreadCustomEditors,

	MainThreadTreeView,

	// --- For MainThread -> ExtHost calls (Mountain -> Cocoon) ---
	ExtHostCommands,

	ExtHostConfiguration,

	ExtHostDiagnostics,

	ExtHostDocuments,

	ExtHostExtensionService,

	ExtHostFileSystemInfo,

	ExtHostLanguageFeatures,

	ExtHostLanguages,

	ExtHostOutputService,

	ExtHostStorage,

	ExtHostTerminalService,

	ExtHostEnvironment,

	ExtHostWebviews,

	ExtHostTelemetry,

	ExtHostChatProvider,

	ExtHostExtensionEnablement,

	ExtHostCustomEditors,

	ExtHostQuickInput,

	ExtHostMessageService,

	ExtHostDialogs,

	ExtHostAuthentication,

	ExtHostDebugService,

	ExtHostTaskService,

	ExtHostManagedSockets,

	ExtHostTreeView,

	ExtHostStatusBar,

	ExtHostSourceControlManagement,

	ExtHostTesting,

	ExtHostDebug,
}

impl Enum {
	/// Returns a string prefix representing the target, used in constructing
	/// fully qualified RPC method names (e.g.
	/// `MainThreadCommands$ExecuteCommand`).
	pub fn GetTargetPrefix(&self) -> String { format!("{:?}", self) }
}
