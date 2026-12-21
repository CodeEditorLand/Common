//! # Common::Probe::Benign: the optional-probe substrings an ENOENT on is noise
//!
//! ## Contract
//!
//! - `Table:&[&str]`: the path substrings an `ENOENT` probe on which is benign
//!   noise, outside the agent and prompt family (those come from Rest's
//!   `promptLocations` fact through the generated `AgentDirectories` table).
//! - `Fn(Path:&str) -> bool`: `true` when `Path` contains any substring in
//!   `Table`.
//! - `MUST` substring match only: no filesystem access, normalisation or
//!   platform awareness (mechanism: `str::contains`).
//!
//! ## Limits
//!
//! - Does not include the agent and prompt paths; the generated
//!   `AgentDirectories::Benign` table owns those.
//! - The list is static; paths outside it return `false`.
//!
//! Because: the same probe paths (workspace files, profile files, logs,
//! external-editor bundles, vim state) were listed in Mountain alone; a shared
//! table lets every Element classify the same probes.

/// Path substrings recognised as optional probes, outside the agent family.
pub const Table:&[&str] = &[
	"/.vscode",
	".vscode/settings.json",
	".vscode/launch.json",
	".vscode/extensions.json",
	".vscode/tasks.json",
	".vscode/mcp.json",
	"agentPlugins",
	"agent-plugins",
	"chatEditingSessions",
	"chatSessions",
	"machineid",
	"terminalSuggestGlobalsCacheV2.json",
	"globalStorage",
	"/User/tasks.json",
	"/User/mcp.json",
	"/User/snippets",
	"/User/keybindings.json",
	"aiGeneratedWorkspaces.json",
	"/.git/config",
	"chatLanguageModels.json",
	"configurationDefaultsOverrides",
	"vscode-chat-images",
	"/output_20",
	"/network.log",
	"/renderer.log",
	"/views.log",
	"/notebook.rendering.log",
	"vscode://schemas-associations/",
	"vscodevim.vim/.registers",
	"/User/globalStorage/",
	"/chatEditingSessions/",
	"/User/prompts",
	"languageDetectionWorkerCache.json",
	"/Applications/Eclipse IDE.app",
	"/Applications/Eclipse.app",
	"/Applications/IntelliJ IDEA.app",
	"/Applications/IntelliJ IDEA CE.app",
	"/Applications/Sublime Text.app",
	"/Applications/Notepad++.app",
	"/Applications/Visual Studio Code.app",
	"/Applications/Xcode.app",
	"/.config/nvim/init.lua",
	"/.config/nvim/init.vim",
	"/.vimrc",
	"/.gvimrc",
	"/state.vscdb",
	"/state.vscdb-journal",
	"/User/workspaceStorage/",
	"/globalStorage/eamodio.gitlens",
	"/globalStorage/GitHub.copilot",
	"/globalStorage/GitHub.copilot-chat",
	"/globalStorage/Anthropic.claude-code",
	"/globalStorage/RooVeterinaryInc.roo-cline",
	".registers",
	"/Sky/Target/product.json",
	"/Rest/Target/product.json",
];

/// Whether `Path` contains any substring listed as an optional probe.
pub fn Fn(Path:&str) -> bool {
	Table.iter().any(|Needle| Path.contains(Needle))
}
