//! # IPC::ChannelStub: the static stub table for unhandled channels
//!
//! ## What this is
//!
//! The channels the workbench calls that have no Mountain handler: one row per
//! channel id, `Methods` the JSON object of method → value. Shapes keep
//! callers from crashing on `undefined` (arrays, tuples, objects and settled
//! Promises where the workbench calls `.map`/`.forEach`/`.then`/destructures
//! directly).
//!
//! JSON has no `undefined` and no Promise, so two sentinel objects carry them:
//! `{"__Stub":"Undefined"}` and `{"__Stub":"Resolved","Value":…}` (a settled
//! Promise of `Value`). `Maintain Codegen Sync` mirrors this table into
//! `Element/Wind/Source/IPC/ChannelStubMap.ts`, whose `HydrateStub` turns the
//! sentinels back into `undefined` and `Promise.resolve`.
//!
//! ## What it refuses
//!
//! - A row whose `Methods` is not a JSON object: `HydrateStub` would not know
//!   what to build, so the scanner in `Maintain Codegen Sync` refuses it.

/// `(Channel, Methods JSON)` rows, in declaration order.
pub const Table:&[(&str, &str)] = &[
	("sign", r#"{"sign":"","createNewMessage":"","validate":true}"#),
	(
		"policy",
		r#"{"serialize":{},"registerPolicyChange":{"__Stub":"Undefined"}}"#,
	),
	("userDataProfiles", r#"{}"#),
	(
		"keyboardLayout",
		r#"{"getKeyboardLayoutData":{"keyboardLayoutInfo":{"model":"pc105","layout":"us","variant":"","options":"","rules":""},"keyboardMapping":{}}}"#,
	),
	("sharedProcess", r#"{}"#),
	(
		"utilityProcessWorker",
		r#"{"createWorker":{"__Stub":"Resolved","Value":{"reason":{"code":0}}},"disposeWorker":{"__Stub":"Undefined"}}"#,
	),
	("meteredConnection", r#"{}"#),
	("webContentExtractor", r#"{}"#),
	("browserElements", r#"{}"#),
	("NativeMcpDiscoveryHelper", r#"{"load":{"__Stub":"Undefined"}}"#),
	("sandboxHelper", r#"{}"#),
	("mcpGateway", r#"{}"#),
	("browserViewGroup", r#"{"getBrowserViews":[]}"#),
	(
		"externalTerminal",
		r#"{"getDefaultTerminalForPlatforms":{"windows":"cmd.exe","linux":"/usr/bin/x-terminal-emulator","osx":"Terminal.app"}}"#,
	),
	(
		"webview",
		r#"{"setIgnoreMenuShortcuts":{"__Stub":"Undefined"},"setContextMenuVisible":{"__Stub":"Undefined"},"hideReference":{"__Stub":"Undefined"},"showReference":{"__Stub":"Undefined"}}"#,
	),
	("watcher", r#"{"setVerboseLogging":{"__Stub":"Undefined"}}"#),
	(
		"urlHandler",
		r#"{"registerHandler":{"__Stub":"Undefined"},"open":false,"create":{"__Stub":"Undefined"}}"#,
	),
	("download", r#"{"download":{"__Stub":"Undefined"}}"#),
	(
		"extensionTipsService",
		r#"{"getImportantExecutableBasedTips":[],"getOtherExecutableBasedTips":[],"getAllWorkSpacesTips":[],"getConfigBasedTips":[],"getImportantExecutableBasedTipsForExecutable":[]}"#,
	),
	(
		"mcpManagement",
		r#"{"getInstalled":[],"install":{"__Stub":"Undefined"},"uninstall":{"__Stub":"Undefined"},"getGalleryServers":[],"getLatest":{"__Stub":"Undefined"}}"#,
	),
	(
		"mcpWorkbenchManagement",
		r#"{"getInstalled":[],"getLocalServers":[],"install":{"__Stub":"Undefined"},"uninstall":{"__Stub":"Undefined"}}"#,
	),
	(
		"userDataSync",
		r#"{"_getInitialData":[0,[],null],"accept":{"__Stub":"Undefined"},"resolveContent":null,"replace":{"__Stub":"Undefined"},"reset":{"__Stub":"Undefined"},"stop":{"__Stub":"Undefined"},"pull":{"__Stub":"Undefined"},"hasPreviouslySynced":false,"hasLocalData":false,"turnOn":{"__Stub":"Undefined"},"turnOff":{"__Stub":"Undefined"}}"#,
	),
	(
		"userDataSyncAccount",
		r#"{"_getInitialData":{"__Stub":"Undefined"},"getAccount":{"__Stub":"Undefined"}}"#,
	),
	("userDataSyncStoreManagement", r#"{"_getInitialData":null}"#),
	(
		"userDataAutoSync",
		r#"{"triggerSync":{"__Stub":"Undefined"},"turnOn":{"__Stub":"Undefined"},"turnOff":{"__Stub":"Undefined"}}"#,
	),
	(
		"languageDetection",
		r#"{"detectLanguage":null,"provideLanguageDetectionHints":{"fileExtensions":{"extensions":[]}}}"#,
	),
	(
		"telemetryAppender",
		r#"{"log":{"__Stub":"Undefined"},"flush":{"__Stub":"Undefined"}}"#,
	),
	(
		"mcpGalleryManifest",
		r#"{"setMcpGalleryManifest":{"__Stub":"Undefined"}}"#,
	),
	(
		"extensionGalleryManifest",
		r#"{"setExtensionGalleryManifest":{"__Stub":"Undefined"}}"#,
	),
	(
		"diagnostics",
		r#"{"getWorkspaceFileExtensions":{"extensions":[]},"getDiagnostics":[],"getSystemInfo":{},"getPerformanceInfo":{},"reportWorkspaceStats":{"configFiles":[],"fileTypes":[],"launchConfigFiles":[]}}"#,
	),
	(
		"test",
		r#"{"getResults":[],"addResult":{"__Stub":"Undefined"},"clearResults":{"__Stub":"Undefined"}}"#,
	),
	("profileStorageListener", r#"{"onDidChange":{"__Stub":"Undefined"}}"#),
	("checksum", r#"{"checksum":""}"#),
	(
		"languagePacks",
		r#"{"getAvailableLanguages":[],"getInstalledLanguages":[],"getBuiltInExtensionTranslationsUri":{"__Stub":"Undefined"}}"#,
	),
	(
		"userDataSyncUtil",
		r#"{"resolveDefaultIgnoredSettings":[],"resolveUserKeybindings":{},"resolveFormattingOptions":{"eol":"\n","insertSpaces":true,"tabSize":4}}"#,
	),
	(
		"userDataSyncMachines",
		r#"{"getMachines":[],"addCurrentMachine":{"__Stub":"Undefined"},"removeCurrentMachine":{"__Stub":"Undefined"},"renameMachine":{"__Stub":"Undefined"},"setEnablements":{"__Stub":"Undefined"}}"#,
	),
	(
		"IUserDataSyncResourceProviderService",
		r#"{"getRemoteSyncedProfiles":[],"getLocalSyncedProfiles":[],"getRemoteSyncResourceHandles":[],"getLocalSyncResourceHandles":[],"getAssociatedResources":[],"getMachineId":{"__Stub":"Undefined"},"getLocalSyncedMachines":[],"resolveContent":null}"#,
	),
	(
		"customEndpointTelemetry",
		r#"{"publicLog":{"__Stub":"Undefined"},"publicLogError":{"__Stub":"Undefined"}}"#,
	),
	(
		"process",
		r#"{"createTunnel":{"id":""},"startTunnel":{},"setAddress":{"__Stub":"Undefined"},"setTunnelInUse":{"__Stub":"Undefined"},"destroyTunnel":{"__Stub":"Undefined"}}"#,
	),
	(
		"remoteTunnel",
		r#"{"getTunnelStatus":{"type":"disconnected"},"getMode":{"active":false},"initialize":{"type":"disconnected"},"startTunnel":{"type":"disconnected"},"stopTunnel":{"__Stub":"Undefined"},"getTunnelName":null,"getAccount":null,"getSessionToken":null}"#,
	),
	("sharedWebContentExtractor", r#"{"readImage":{"__Stub":"Undefined"}}"#),
	(
		"playwright",
		r#"{"__initialize":{"__Stub":"Undefined"},"click":{"__Stub":"Undefined"},"hover":{"__Stub":"Undefined"},"drag":{"__Stub":"Undefined"},"fill":{"__Stub":"Undefined"},"select":{"__Stub":"Undefined"},"screenshot":null,"snapshot":null,"evaluate":null}"#,
	),
	(
		"v8InspectProfiling",
		r#"{"startProfiling":"","stopProfiling":{"nodes":[],"samples":[],"timeDeltas":[],"startTime":0,"endTime":0}}"#,
	),
];

#[cfg(test)]
mod tests {
	use std::path::PathBuf;

	use super::Table;

	/// Guards against drift between `Table` and its TS mirror at
	/// `Element/Wind/Source/IPC/ChannelStubMap.ts`. A standalone Common
	/// checkout has no Wind sibling: that is `NotEvaluated`, never agreement.
	#[test]
	fn StubMirrorAgrees() {
		let At = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/IPC/ChannelStubMap.ts");

		let Text = match std::fs::read_to_string(&At) {
			Ok(Each) => Each,

			Err(_) => {
				println!("NotEvaluated: {} missing", At.display());

				return;
			},
		};

		for (Channel, Methods) in Table {
			let Row =
				format!("	{{ Channel: \"{Channel}\", Methods: {Methods} }},\n");

			assert!(
				Text.contains(&Row),
				"stub row {Channel} missing from ChannelStubMap.ts"
			);
		}

		let Rows = Text
			.lines()
			.filter(|Line| Line.starts_with("	{ Channel: "))
			.count();

		assert_eq!(Rows, Table.len());
	}
}
