//! # IPC::Channel::Route::StockChannel: typed disable rows for stock main-process channels

/// `(Channel, Reason)` rows for stock VS Code main-process `registerChannel`
/// names that have no Land wire owner. Every row is an explicit owned
/// decision: the channel is not silently dropped and the wire-ownership gate
/// refuses any upstream channel absent from the Land wire domains, the alias
/// table and this table. `Reason` is one of `AgentHostAbsent`,
/// `ElectronMainOnly`, `NoLandBackend`, `PtyHostServerOnly`,
/// `RemoteServerOnly`, `RemoteTunnelDisabled`, `SecondInstanceNodeIPC`,
/// `SharedProcessOnly` or `TestFixture`. The stock `github`,
/// `githubCredentials` and `localTranscription` channels are Land wire domains
/// (`github:*`, `githubCredentials:*`, `localTranscription:*`), not disable
/// rows.
///
/// `AgentHostAbsent` marks the stock agent-host channel family: the local
/// `agentHost` protocol and client channels (`agentHost`, `agentHostProtocol`,
/// `agentHostProxy`, `agentHostClientByokLm`, `agentHostClientCommands`,
/// `agentHostClientForwarding`, `agentHostClientProxy`, `agentHostLogger`,
/// `agentHostConnectionTracker`, `agentHostManagement`,
/// `agentHostMcpOAuthMetadata`), the remote agent hosts (`sshRemoteAgentHost`,
/// `wslRemoteAgentHost`, `devContainerAgentHost`, `tunnelAgentHost`) and their
/// installers (`appleContainerInstaller`, `cloudSandboxPortRelay`). Upstream
/// owns those services in the Electron shared process and electron-browser
/// main process (`sharedProcessMain.ts`, `platform/agentHost/**`); Land ships
/// no agent-host service and no Electron shared process, so every row is an
/// explicit typed Disabled decision, projected by Maintain Codegen Sync into
/// Mountain's `HandlerRegistry::STOCK_CHANNELS` and reported by the
/// requested-channel gate through `ChannelServer::Registry::KnownUnserved`.
/// Remote agent-host sessions stay Disabled with this reason, never a silent
/// no-op.
// Generated from Common::IPC::Descriptor::Table::Routes() by Maintain Codegen Sync; do not edit rows by hand.
pub const Const: &[(&str, &str)] = &[
	("agentHost", "AgentHostAbsent"),
	("agentHostClientByokLm", "AgentHostAbsent"),
	("agentHostClientCommands", "AgentHostAbsent"),
	("agentHostClientForwarding", "AgentHostAbsent"),
	("agentHostClientProxy", "AgentHostAbsent"),
	("agentHostConnectionTracker", "AgentHostAbsent"),
	("agentHostLogger", "AgentHostAbsent"),
	("agentHostManagement", "AgentHostAbsent"),
	("agentHostMcpOAuthMetadata", "AgentHostAbsent"),
	("agentHostProtocol", "AgentHostAbsent"),
	("agentHostProxy", "AgentHostAbsent"),
	("appleContainerInstaller", "AgentHostAbsent"),
	("cloudSandboxPortRelay", "AgentHostAbsent"),
	("devContainerAgentHost", "AgentHostAbsent"),
	("sshRemoteAgentHost", "AgentHostAbsent"),
	("tunnelAgentHost", "AgentHostAbsent"),
	("wslRemoteAgentHost", "AgentHostAbsent"),
	("sandboxHelper", "ElectronMainOnly"),
	("unattendedRestart", "ElectronMainOnly"),
	("onboardingTryout", "NoLandBackend"),
	("heartbeat", "PtyHostServerOnly"),
	("ptyHost", "PtyHostServerOnly"),
	("ptyHostWindow", "PtyHostServerOnly"),
	("remoteExtensionsScanner", "RemoteServerOnly"),
	("remoteFilesystem", "RemoteServerOnly"),
	("remoteResourceHandler", "RemoteServerOnly"),
	("remoteextensionsenvironment", "RemoteServerOnly"),
	("remoteterminal", "RemoteServerOnly"),
	("request", "RemoteServerOnly"),
	("sharedProcessTunnel", "RemoteServerOnly"),
	("telemetry", "RemoteServerOnly"),
	("remoteTunnel", "RemoteTunnelDisabled"),
	("launch", "SecondInstanceNodeIPC"),
	("extensionRecommendationNotification", "SharedProcessOnly"),
	("channel", "TestFixture"),
	("client1", "TestFixture"),
	("client2", "TestFixture"),
	("subscriptions", "TestFixture"),
];
