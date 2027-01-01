//! # IPC::Channel::Priority::Priority: Echo scheduler lane for a channel

impl Enum {

	/// Echo scheduler lane for this channel: `High` for direct user action,
	/// `Low` for background work, `Normal` otherwise. `const` so static
	/// command descriptor tables can derive their lane at compile time.
	pub const fn Priority(&self) -> Lane {
		use Enum::*;

		match self {
			// --- Direct user action -> High ---
			CommandsExecute
			| CocoonExtensionHostMessage
			| ExtensionsInstall
			| ExtensionsUninstall
			| ExtensionsReinstall
			| FileRead
			| FileReadBinary
			| FileReadFile
			| FileStat
			| FileExists
			| FileOpen
			| FileWrite
			| FileWriteBinary
			| FileWriteFile
			| FileDelete
			| FileCopy
			| FileMove
			| FileRename
			| FileMkdir
			| KeybindingLookup
			| MenubarUpdateMenubar
			| ModelRevert
			| ModelSetEncoding
			| ModelSetReadonly
			| ModelUpdateContent
			| NativeOpenExternal
			| NativeShowItemInFolder
			| NotificationShow
			| NotificationShowProgress
			| NotificationUpdateProgress
			| NotificationEndProgress
			| TerminalCreate
			| TerminalSendText
			| TerminalShow
			| TerminalHide
			| TerminalDispose
			| WorkSpacesEnterWorkSpace
			| WorkSpacesAddFolder
			| WorkSpacesRemoveFolder
			| WorkSpacesCreateUntitledWorkSpace
			| WorkSpacesDeleteUntitledWorkSpace => Lane::High,

			// --- Background / deferrable -> Low ---
			GitClone
			| GitFetch
			| GitPull
			| GitRevListCount
			| SearchFindFiles
			| SearchFindInFiles
			| WorkspaceFind
			| WorkspaceFindFiles
			| LogCreateLogger
			| LogRegisterLogger
			| LoggerCreateLogger
			| LoggerCritical
			| LoggerDebug
			| LoggerDeregisterLogger
			| LoggerError
			| LoggerFlush
			| LoggerGetLevel
			| LoggerGetRegisteredLoggers
			| LoggerInfo
			| LoggerLog
			| LoggerRegisterLogger
			| LoggerSetLevel
			| LoggerSetVisibility
			| LoggerTrace
			| LoggerWarn
			| StorageOptimize
			| UpdateCheckForUpdates
			| UpdateDownloadUpdate
			| UpdateApplyUpdate
			| UpdateIsLatestVersion
			| UpdateQuitAndInstall
			| ExtensionsQuery
			| ExtensionsGetRecommendations
			| ExtensionsGetExtensions
			| ExtensionsGetExtensionsControlManifest
			| ExtensionsGetUninstalled
			| ExtensionsUpdateMetadata
			| DiagnosticLog
			| StorageOnDidChangeItems
			| StorageLogStorage
			| WorkSpacesOnDidChangeWorkSpaceFolders
			| WorkSpacesOnDidChangeWorkSpaceName => Lane::Low,

			// --- Everything else -> Normal ---
			_ => Lane::Normal,
		}
	}
}

use super::{super::Enum, ChannelPriorityEnum as Lane};
