//! # Telemetry::Schema::Row::Event::Table: the closed table of first-party telemetry events

/// The closed table of first-party telemetry events.
pub const Const: &[Event] = &[
	// Common::Telemetry capture shapes (tier templated).
	Span::Fn(
		"land:{tier}:session:start",
		"SessionStart",
		Severity::Info,
		Privacy::Operational,
		&[
			Whole::Fn("pid", true, Privacy::Identifier, "pid"),
			Text::Fn("os", true, Privacy::Operational, "os"),
			Text::Fn("arch", true, Privacy::Operational, "arch"),
		],
	),
	Point::Fn(
		"land:{tier}:error",
		"Error",
		Severity::Error,
		Privacy::Operational,
		&[
			Text::Fn("error_tag", true, Privacy::Operational, "error_tag"),
			Text::Fn(
				"error_message",
				true,
				Privacy::Sensitive,
				"error_message",
			),
		],
	),
	// Sidecar bind and scheduler events.
	Point::Fn(
		"land:mist:server:start",
		"MistServerStart",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("address", true, Privacy::Identifier, "address"),
			Whole::Fn("port", true, Privacy::Operational, "port"),
		],
	),
	Point::Fn(
		"land:echo:scheduler:start",
		"EchoSchedulerStart",
		Severity::Info,
		Privacy::Operational,
		&[Whole::Fn(
			"worker_count",
			true,
			Privacy::Operational,
			"worker_count",
		)],
	),
	// Mountain IPC: one span per non-high-frequency invocation.
	Event {
		ID: "land:mountain:ipc:{command}",

		Variant: "MountainIPC",

		Kind: EventKind::Span,

		Severity: Severity::Info,

		Privacy: Privacy::Operational,

		OTelName: "land:mountain:ipc:{command}",

		OneDSName: "land:mountain:ipc:{command}",

		ErrorSuffix: true,

		Properties: &[Text::Fn(
			"ipc.command",
			true,
			Privacy::Operational,
			"ipc.command",
		)],
	},
	// Mountain lifecycle.
	Point::Fn(
		"lifecycle:state:build:error",
		"LifecycleStateBuildError",
		Severity::Error,
		Privacy::Operational,
		&[
			Text::Fn(
				"lifecycle.phase",
				true,
				Privacy::Operational,
				"lifecycle.phase",
			),
			Text::Fn("error", true, Privacy::Sensitive, "error"),
		],
	),
	Point::Fn(
		"lifecycle:state:initialized",
		"LifecycleStateInitialized",
		Severity::Info,
		Privacy::Operational,
		&[Text::Fn(
			"lifecycle.phase",
			true,
			Privacy::Operational,
			"lifecycle.phase",
		)],
	),
	Span::Fn(
		"lifecycle:state:build",
		"LifecycleStateBuild",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn(
				"lifecycle.phase",
				true,
				Privacy::Operational,
				"lifecycle.phase",
			),
			Text::Fn("validation", true, Privacy::Operational, "validation"),
		],
	),
	// Wire id is frozen (`config` slug); the generated variant carries the
	// canonical full-word name.
	Span::Fn(
		"lifecycle:config:initialize",
		"LifecycleConfigurationInitialize",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span::Fn(
		"lifecycle:extensions:scan",
		"LifecycleExtensionsScan",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span::Fn(
		"lifecycle:vine:start",
		"LifecycleVineStart",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span::Fn(
		"lifecycle:air:start",
		"LifecycleAirStart",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span::Fn(
		"lifecycle:cocoon:start",
		"LifecycleCocoonStart",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span::Fn(
		"lifecycle:grove:start",
		"LifecycleGroveStart",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span::Fn(
		"lifecycle:postsetup:complete",
		"LifecyclePostSetupComplete",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Point::Fn(
		"mountain:lifecycle:phase",
		"MountainLifecyclePhase",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn(
				"lifecycle.phase",
				true,
				Privacy::Operational,
				"lifecycle.phase",
			),
			Text::Fn(
				"lifecycle.transition",
				true,
				Privacy::Operational,
				"lifecycle.transition",
			),
		],
	),
	// Mountain webview spans.
	Span::Fn(
		"webview.setHtml",
		"WebviewSetHTML",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("handle", true, Privacy::Identifier, "handle"),
			Text::Fn("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span::Fn(
		"webview.setOptions",
		"WebviewSetOptions",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("handle", true, Privacy::Identifier, "handle"),
			Text::Fn("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span::Fn(
		"webview.create",
		"WebviewCreate",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("viewType", true, Privacy::Operational, "viewType"),
			Text::Fn("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span::Fn(
		"webview.dispose",
		"WebviewDispose",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("handle", true, Privacy::Identifier, "handle"),
			Text::Fn("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span::Fn(
		"webview.reveal",
		"WebviewReveal",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("handle", true, Privacy::Identifier, "handle"),
			Text::Fn("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span::Fn(
		"webview.postMessage",
		"WebviewPostMessage",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("handle", true, Privacy::Identifier, "handle"),
			Text::Fn("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	// Mountain diagnostics events.
	Point::Fn(
		"mountain:diagnostics:set",
		"MountainDiagnosticsSet",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn(
				"diagnostics.owner",
				true,
				Privacy::Identifier,
				"diagnostics.owner",
			),
			Whole::Fn(
				"diagnostics.entries",
				true,
				Privacy::Operational,
				"diagnostics.entries",
			),
			Whole::Fn(
				"diagnostics.changed_uris",
				true,
				Privacy::Operational,
				"diagnostics.changed_uris",
			),
		],
	),
	Point::Fn(
		"mountain:diagnostics:cleared",
		"MountainDiagnosticsCleared",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn(
				"diagnostics.owner",
				true,
				Privacy::Identifier,
				"diagnostics.owner",
			),
			Whole::Fn(
				"diagnostics.cleared_uris",
				true,
				Privacy::Operational,
				"diagnostics.cleared_uris",
			),
		],
	),
	Point::Fn(
		"mountain:diagnostics:history",
		"MountainDiagnosticsHistory",
		Severity::Info,
		Privacy::Operational,
		&[Whole::Fn(
			"diagnostics.history_entries",
			true,
			Privacy::Operational,
			"diagnostics.history_entries",
		)],
	),
	Point::Fn(
		"mountain:diagnostics:suppressed",
		"MountainDiagnosticsSuppressed",
		Severity::Info,
		Privacy::Operational,
		&[Whole::Fn(
			"diagnostics.suppressed_markers",
			true,
			Privacy::Operational,
			"diagnostics.suppressed_markers",
		)],
	),
	Point::Fn(
		"mountain:diagnostics:export",
		"MountainDiagnosticsExport",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn(
				"diagnostics.export_format",
				true,
				Privacy::Operational,
				"diagnostics.export_format",
			),
			Whole::Fn(
				"diagnostics.export_resources",
				true,
				Privacy::Operational,
				"diagnostics.export_resources",
			),
		],
	),
	// Sidecar transport spans.
	Span::Fn(
		"ipc.sidecar.notify",
		"IPCSideCarNotify",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("sidecar", true, Privacy::Operational, "sidecar"),
			Text::Fn("method", true, Privacy::Operational, "method"),
			Text::Fn("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span::Fn(
		"ipc.sidecar.notify.batch",
		"IPCSideCarNotifyBatch",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("sidecar", true, Privacy::Operational, "sidecar"),
			Text::Fn("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span::Fn(
		"ipc.sidecar.request",
		"IPCSideCarRequest",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("sidecar", true, Privacy::Operational, "sidecar"),
			Text::Fn("method", true, Privacy::Operational, "method"),
			Text::Fn("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	// Extension management spans.
	Span::Fn(
		"extensions:uninstall:noop-missing-id",
		"ExtensionsUninstallNoopMissingID",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span::Fn(
		"extensions:uninstall:ok",
		"ExtensionsUninstallOK",
		Severity::Info,
		Privacy::Operational,
		&[Text::Fn(
			"extension.identifier",
			true,
			Privacy::Identifier,
			"extension.identifier",
		)],
	),
	Span::Fn(
		"extensions:install:noop-missing-arg",
		"ExtensionsInstallNoopMissingArgument",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span::Fn(
		"extensions:install:noop-not-vsix",
		"ExtensionsInstallNoopNotVSIX",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span::Fn(
		"extensions:install:ok",
		"ExtensionsInstallOK",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn(
				"extension.identifier",
				true,
				Privacy::Identifier,
				"extension.identifier",
			),
			Text::Fn(
				"extension.version",
				true,
				Privacy::Operational,
				"extension.version",
			),
		],
	),
	// Update spans.
	Span::Fn(
		"update:apply",
		"UpdateApply",
		Severity::Info,
		Privacy::Operational,
		&[Text::Fn("update.stage", true, Privacy::Operational, "update.stage")],
	),
	Span::Fn(
		"update:check",
		"UpdateCheck",
		Severity::Info,
		Privacy::Operational,
		&[Text::Fn("update.stage", true, Privacy::Operational, "update.stage")],
	),
	Span::Fn(
		"update:download",
		"UpdateDownload",
		Severity::Info,
		Privacy::Operational,
		&[Text::Fn("update.stage", true, Privacy::Operational, "update.stage")],
	),
	// Extension host, tile, RPC and effect spans.
	// Wire id and attribute keys are frozen (`exthost` slug); the generated
	// variant and property constants carry the canonical full-word names.
	Span::Fn(
		"mountain:exthost:request",
		"MountainExtensionHostRequest",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn(
				"exthost.method",
				true,
				Privacy::Operational,
				"exthost.method",
			),
			Text::Fn(
				"exthost.outcome",
				true,
				Privacy::Operational,
				"exthost.outcome",
			),
		],
	),
	Span::Fn(
		"mountain:tile:dispatch",
		"MountainTileDispatch",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn(
				"tile.surface",
				true,
				Privacy::Operational,
				"tile.surface",
			),
			Text::Fn(
				"tile.outcome",
				true,
				Privacy::Operational,
				"tile.outcome",
			),
		],
	),
	Span::Fn(
		"mountain:rpc:handler",
		"MountainRPCHandler",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("rpc.sidecar", true, Privacy::Operational, "rpc.sidecar"),
			Text::Fn("rpc.method", true, Privacy::Operational, "rpc.method"),
			Text::Fn("rpc.outcome", true, Privacy::Operational, "rpc.outcome"),
		],
	),
	Span::Fn(
		"mountain:track:effect",
		"MountainTrackEffect",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn(
				"track.method",
				true,
				Privacy::Operational,
				"track.method",
			),
			Text::Fn(
				"track.outcome",
				true,
				Privacy::Operational,
				"track.outcome",
			),
		],
	),
	Point::Fn(
		"telemetry:publicLog",
		"TelemetryPublicLog",
		Severity::Info,
		Privacy::Operational,
		&[
			Text::Fn("event.name", true, Privacy::Operational, "event.name"),
			Text::Fn(
				"telemetry.source",
				true,
				Privacy::Operational,
				"telemetry.source",
			),
		],
	),
];

use super::{
	super::super::{
		Construct::{Point, Span, Text, Whole},
		Vocabulary::{
			EventKind::Enum as EventKind,
			Privacy::Enum as Privacy,
			Severity::Enum as Severity,
		},
	},
	Struct as Event,
};
