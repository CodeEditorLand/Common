//! # IPC::ChannelStub: the authored stub table and its refusal
//!
//! ## Contract
//!
//! - `Table: &[(&str, &str)]` holds `(Channel, Methods JSON)` rows for channels
//!   the workbench calls that have no Mountain handler; it is the authored
//!   source for Wind's generated `ChannelStubMap.ts`.
//! - `MUST` encode `undefined` as `{"__Stub":"Undefined"}` and a settled
//!   Promise as `{"__Stub":"Resolved","Value":...}` (mechanism: documented JSON
//!   sentinel convention).
//! - `MUST` keep every row mirrored in
//!   `Element/Wind/Source/IPC/ChannelStubMap.ts` (mechanism: `StubMirrorAgrees`
//!   test).
//! - `Declared(Channel, Method) -> Result<Value, Common::Enum>` returns the
//!   declared value for a listed channel/method and refuses an unlisted channel
//!   or method with `Common::Enum::IPCError` naming both (mechanism: `Table`
//!   lookup, `serde_json` parse and the `Declared*` tests).
//! - `Resolve(Channel, Method) -> Result<Value, Common::Enum>` is the honest
//!   dispatch refusal: every row in `Table` is an inert workbench stub, so
//!   `Resolve` refuses it with `Common::Enum::NotImplemented` naming the
//!   channel, method and the lane-owned Elements that own the behaviour (Wind
//!   hydration, Mountain handlers); unlisted channels/methods are refused with
//!   `Common::Enum::IPCError` (mechanism: `Table` lookup and the `Resolve*`
//!   tests).
//! - `MUST NOT` answer an unlisted channel or method silently, and `MUST NOT`
//!   report a stub row as executed (mechanism: `Resolve` returns `Err`).
//!
//! ## Limits
//!
//! - Does not execute the live workbench dispatch: hydration of the `__Stub`
//!   sentinels and the routing of unhandled channels live in the lane-owned
//!   Wind Element (`Element/Wind/Source/IPC/ChannelStub.ts` and
//!   `Element/Wind/Source/Service/TauriMainProcessService.ts`); real channel
//!   handlers live in Mountain's IPC router. Common owns the authored table,
//!   the `Declared` lookup and the honest `Resolve` refusal only.
//! - Does not hydrate the sentinels: `Declared` returns the declared JSON
//!   verbatim, including `{"__Stub":...}`; Wind's `HydrateStub` owns that.
//! - Does not validate that `Methods` is a JSON object: the scanner in
//!   `Maintain Codegen Sync` refuses a non-object row. A standalone Common
//!   checkout reports `NotEvaluated` instead of agreement.

use serde_json::Value;

use crate::Error::Common;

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

/// Looks up the declared value for one stub method without executing it.
///
/// Returns the declared JSON value verbatim (including `{"__Stub":...}`
/// sentinels) or refuses with `Common::Enum::IPCError` when the channel has no
/// row or the row does not declare `Method`.
pub fn Declared(Channel:&str, Method:&str) -> Result<Value, Common::Enum> {

	let (_, Methods) =
		Table.iter().find(|(Name, _)| *Name == Channel).ok_or_else(|| {
			Common::Enum::IPCError {
				Description:format!(
					"No stub row for channel '{Channel}'; unhandled-channel dispatch \
				 belongs to Wind's IPC/ChannelStub.ts and Mountain's IPC router"
				),
			}
		})?;

	let Parsed:Value =
		serde_json::from_str(Methods).map_err(Common::Enum::from)?;

	Parsed.get(Method).cloned().ok_or_else(|| {
		Common::Enum::IPCError {
			Description:format!(
				"Channel '{Channel}' declares no stub method '{Method}'; refusing \
			 rather than answering silently"
			),
		}
	})
}

/// Refuses to execute a stub method, naming the lane-owned Elements that own
/// the behaviour.
///
/// `Table` rows are inert workbench stubs: Common cannot dispatch them.
/// Hydration belongs to Wind's `IPC/ChannelStub.ts` and real handlers belong
/// to Mountain's IPC router. A listed row returns
/// `Common::Enum::NotImplemented`; an unlisted channel or method returns
/// `Common::Enum::IPCError` from `Declared`.
pub fn Resolve(Channel:&str, Method:&str) -> Result<Value, Common::Enum> {

	Declared(Channel, Method)?;

	Err(Common::Enum::NotImplemented {
		FeatureName:format!(
			"IPC channel '{Channel}' method '{Method}' (inert workbench stub; \
			 hydration is owned by Wind's IPC/ChannelStub.ts and real handlers \
			 are owned by Mountain's IPC router)"
		),
	})
}

/// Proves `Table` matches its TypeScript mirror.
#[cfg(test)]
mod tests {
	use std::path::PathBuf;

	use super::{Declared, Resolve, Table};

	use crate::Error::Common;

	/// A listed channel/method exposes its declared value through `Declared`.
	#[test]
	fn DeclaredReturnsDeclaredMethod() {
		assert_eq!(
			Declared("sign", "validate").expect("listed method"),

			serde_json::json!(true)
		);
	}

	/// Sentinels stay verbatim in the Rust value; hydration is Wind's.
	#[test]
	fn DeclaredPreservesSentinels() {
		assert_eq!(
			Declared("policy", "registerPolicyChange").expect("listed method"),

			serde_json::json!({ "__Stub":"Undefined" })
		);
	}

	/// A listed stub row is refused honestly by `Resolve`, naming both owning
	/// Elements instead of pretending the stub ran.
	#[test]
	fn ResolveRefusesListedStub() {
		match Resolve("sign", "validate") {
			Err(Common::Enum::NotImplemented { FeatureName }) => {
				assert!(FeatureName.contains("sign"), "{FeatureName}");

				assert!(FeatureName.contains("validate"), "{FeatureName}");

				assert!(FeatureName.contains("Wind"), "{FeatureName}");

				assert!(FeatureName.contains("Mountain"), "{FeatureName}");
			},

			Other => panic!("expected NotImplemented refusal, got {Other:?}"),
		}
	}

	/// An unlisted channel is refused by name, never answered silently.
	#[test]
	fn ResolveRefusesUnknownChannel() {
		match Resolve("noSuchChannel", "noSuchMethod") {
			Err(Common::Enum::IPCError { Description }) => {
				assert!(Description.contains("noSuchChannel"), "{Description}");
			},

			Other => panic!("expected IPCError refusal, got {Other:?}"),
		}
	}

	/// A listed channel with an unlisted method is refused by both names.
	#[test]
	fn ResolveRefusesUnknownMethod() {
		match Resolve("sign", "noSuchMethod") {
			Err(Common::Enum::IPCError { Description }) => {
				assert!(Description.contains("sign"), "{Description}");

				assert!(Description.contains("noSuchMethod"), "{Description}");
			},

			Other => panic!("expected IPCError refusal, got {Other:?}"),
		}
	}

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
