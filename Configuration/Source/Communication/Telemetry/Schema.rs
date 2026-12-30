//! # Telemetry::Schema: the one authored telemetry schema for every Element
//!
//! ## Contract
//!
//! - `EVENTS` is the closed table of first-party telemetry events: stable wire
//!   id, generated Rust/TS variant, kind (span, event or browser mark),
//!   severity, privacy class, OTel span name, 1DS event name and typed
//!   properties. `MARKS` is the closed table of `land:*` browser performance
//!   marks that Sky's OTel bridge exports as spans.
//! - `Validate()` refuses duplicate ids or variants, empty names, malformed
//!   property keys and duplicate property keys (mechanism: `Result`).
//! - `Validate_Event(ID, Properties)` refuses unknown events, unknown
//!   properties, missing required properties and values that do not match the
//!   declared type (mechanism: `Refusal`).
//! - `Render_Rust()`, `Render_TypeScript()` and `Render_TypeScript_Constants()`
//!   are pure functions of this table; Common's build script validates the
//!   schema, writes all checked-in projections and reruns when this file
//!   changes. The projections share one packed string pool, parallel `u16`
//!   columns and const `fn` builders instead of per-row literals; the compact
//!   `TelemetrySchema/Constants.ts` module carries the event and property
//!   constants and is re-exported by the main TypeScript projection.
//! - `Digest()` is the FNV-1a 64-bit provenance stamp carried in both generated
//!   projections.
//! - Wire identifiers are a frozen external contract: `ID`, `OTelName` and
//!   `OneDSName` are emitted verbatim over OTLP/1DS and matched by name in the
//!   Maintain performance catalog and external dashboards, so historical
//!   lowercase slugs such as `lifecycle:config:initialize` and
//!   `mountain:exthost:request` are preserved verbatim. The generated Rust/TS
//!   `Variant` names and property constants follow `work-naming`
//!   (`LifecycleConfigurationInitialize`, `MountainExtensionHostRequest`,
//!   `ExtHostMethod`); renaming a wire identifier requires an explicit
//!   compatibility/migration decision, not a naming pass.
//!
//! ## Limits
//!
//! - Pure `std` only: no I/O, no clock, no serialization crate; the build
//!   script owns writing the rendered files.
//! - Privacy classes are classification only; consent stays with
//!   `Telemetry::Allowed` and the runtime configuration.
//! - Dynamic rows carry `{tier}` or `{command}`; `Resolve` matches them against
//!   the closed `TIERS` list or a non-empty wire command.

/// Schema version stamped into generated projections.
pub const VERSION:&str = "1.0.0";

/// Owner that holds the authored rows.
pub const OWNER:&str = "Common::Telemetry::Schema";

/// Privacy class of an event or property.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Privacy {
	Public,

	Operational,

	Identifier,

	Sensitive,
}

impl Privacy {
	/// Canonical lowercase word shared with both projections.
	pub fn AsStr(self) -> &'static str {
		match self {
			Privacy::Public => "public",

			Privacy::Operational => "operational",

			Privacy::Identifier => "identifier",

			Privacy::Sensitive => "sensitive",
		}
	}
}

/// Severity class of an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Severity {
	Debug,

	Info,

	Warn,

	Error,
}

impl Severity {
	/// Canonical lowercase word shared with both projections.
	pub fn AsStr(self) -> &'static str {
		match self {
			Severity::Debug => "debug",

			Severity::Info => "info",

			Severity::Warn => "warn",

			Severity::Error => "error",
		}
	}
}

/// Declared value type of a property.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropertyType {
	String,

	Integer,

	Boolean,
}

impl PropertyType {
	/// Canonical lowercase word shared with both projections.
	pub fn AsStr(self) -> &'static str {
		match self {
			PropertyType::String => "string",

			PropertyType::Integer => "integer",

			PropertyType::Boolean => "boolean",
		}
	}
}

/// Kind of emitted telemetry record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventKind {
	Span,

	Event,

	Mark,
}

impl EventKind {
	/// Canonical lowercase word shared with both projections.
	pub fn AsStr(self) -> &'static str {
		match self {
			EventKind::Span => "span",

			EventKind::Event => "event",

			EventKind::Mark => "mark",
		}
	}
}

/// Why an event or property set was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
	UnknownEvent,

	UnknownProperty,

	MissingProperty,

	InvalidPropertyValue,
}

impl Refusal {
	/// Canonical lowercase kebab word shared with both projections.
	pub fn AsStr(self) -> &'static str {
		match self {
			Refusal::UnknownEvent => "unknown-event",

			Refusal::UnknownProperty => "unknown-property",

			Refusal::MissingProperty => "missing-property",

			Refusal::InvalidPropertyValue => "invalid-property-value",
		}
	}
}

/// One typed property of an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Property {
	pub Key:&'static str,

	pub Type:PropertyType,

	pub Required:bool,

	pub Privacy:Privacy,

	pub OTelAttribute:&'static str,

	pub OneDSKey:&'static str,
}

/// One authored telemetry event row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
	pub ID:&'static str,

	pub Variant:&'static str,

	pub Kind:EventKind,

	pub Severity:Severity,

	pub Privacy:Privacy,

	pub OTelName:&'static str,

	pub OneDSName:&'static str,

	pub ErrorSuffix:bool,

	pub Properties:&'static [Property],
}

/// Closed list of tiers accepted in `{tier}` templates.
pub const TIERS:&[&str] =
	&["mountain", "air", "echo", "rest", "grove", "mist", "sidecar", "common"];

const fn Text(
	Key:&'static str,

	Required:bool,

	Privacy:Privacy,

	OTelAttribute:&'static str,
) -> Property {
	Property {
		Key,

		Type:PropertyType::String,

		Required,

		Privacy,

		OTelAttribute,

		OneDSKey:Key,
	}
}

const fn Whole(
	Key:&'static str,

	Required:bool,

	Privacy:Privacy,

	OTelAttribute:&'static str,
) -> Property {
	Property {
		Key,

		Type:PropertyType::Integer,

		Required,

		Privacy,

		OTelAttribute,

		OneDSKey:Key,
	}
}

const fn Flag(
	Key:&'static str,

	Required:bool,

	Privacy:Privacy,

	OTelAttribute:&'static str,
) -> Property {
	Property {
		Key,

		Type:PropertyType::Boolean,

		Required,

		Privacy,

		OTelAttribute,

		OneDSKey:Key,
	}
}

const fn Span(
	ID:&'static str,

	Variant:&'static str,

	Severity:Severity,

	Privacy:Privacy,

	Properties:&'static [Property],
) -> Event {
	Event {
		ID,

		Variant,

		Kind:EventKind::Span,

		Severity,

		Privacy,

		OTelName:ID,

		OneDSName:ID,

		ErrorSuffix:false,

		Properties,
	}
}

const fn Point(
	ID:&'static str,

	Variant:&'static str,

	Severity:Severity,

	Privacy:Privacy,

	Properties:&'static [Property],
) -> Event {
	Event {
		ID,

		Variant,

		Kind:EventKind::Event,

		Severity,

		Privacy,

		OTelName:ID,

		OneDSName:ID,

		ErrorSuffix:false,

		Properties,
	}
}

/// Detail property table for the one browser mark that carries
/// `detail.available`.
pub const MARK_PROBE_PROPERTIES:&[Property] =
	&[Flag("available", false, Privacy::Operational, "available")];

/// Optional detail property table for a browser mark id.
pub fn MarkProperties(ID:&str) -> &'static [Property] {
	if ID == "land:browserproxy:proxy:probe" {
		MARK_PROBE_PROPERTIES
	} else {
		&[]
	}
}

/// The closed table of first-party telemetry events.
pub const EVENTS:&[Event] = &[
	// Common::Telemetry capture shapes (tier templated).
	Span(
		"land:{tier}:session:start",
		"SessionStart",
		Severity::Info,
		Privacy::Operational,
		&[
			Whole("pid", true, Privacy::Identifier, "pid"),
			Text("os", true, Privacy::Operational, "os"),
			Text("arch", true, Privacy::Operational, "arch"),
		],
	),
	Point(
		"land:{tier}:error",
		"Error",
		Severity::Error,
		Privacy::Operational,
		&[
			Text("error_tag", true, Privacy::Operational, "error_tag"),
			Text("error_message", true, Privacy::Sensitive, "error_message"),
		],
	),
	// Sidecar bind and scheduler events.
	Point(
		"land:mist:server:start",
		"MistServerStart",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("address", true, Privacy::Identifier, "address"),
			Whole("port", true, Privacy::Operational, "port"),
		],
	),
	Point(
		"land:echo:scheduler:start",
		"EchoSchedulerStart",
		Severity::Info,
		Privacy::Operational,
		&[Whole("worker_count", true, Privacy::Operational, "worker_count")],
	),
	// Mountain IPC: one span per non-high-frequency invocation.
	Event {
		ID:"land:mountain:ipc:{command}",

		Variant:"MountainIPC",

		Kind:EventKind::Span,

		Severity:Severity::Info,

		Privacy:Privacy::Operational,

		OTelName:"land:mountain:ipc:{command}",

		OneDSName:"land:mountain:ipc:{command}",

		ErrorSuffix:true,

		Properties:&[Text(
			"ipc.command",
			true,
			Privacy::Operational,
			"ipc.command",
		)],
	},
	// Mountain lifecycle.
	Point(
		"lifecycle:state:build:error",
		"LifecycleStateBuildError",
		Severity::Error,
		Privacy::Operational,
		&[
			Text(
				"lifecycle.phase",
				true,
				Privacy::Operational,
				"lifecycle.phase",
			),
			Text("error", true, Privacy::Sensitive, "error"),
		],
	),
	Point(
		"lifecycle:state:initialized",
		"LifecycleStateInitialized",
		Severity::Info,
		Privacy::Operational,
		&[Text(
			"lifecycle.phase",
			true,
			Privacy::Operational,
			"lifecycle.phase",
		)],
	),
	Span(
		"lifecycle:state:build",
		"LifecycleStateBuild",
		Severity::Info,
		Privacy::Operational,
		&[
			Text(
				"lifecycle.phase",
				true,
				Privacy::Operational,
				"lifecycle.phase",
			),
			Text("validation", true, Privacy::Operational, "validation"),
		],
	),
	// Wire id is frozen (`config` slug); the generated variant carries the
	// canonical full-word name.
	Span(
		"lifecycle:config:initialize",
		"LifecycleConfigurationInitialize",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span(
		"lifecycle:extensions:scan",
		"LifecycleExtensionsScan",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span(
		"lifecycle:vine:start",
		"LifecycleVineStart",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span(
		"lifecycle:air:start",
		"LifecycleAirStart",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span(
		"lifecycle:cocoon:start",
		"LifecycleCocoonStart",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span(
		"lifecycle:postsetup:complete",
		"LifecyclePostSetupComplete",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Point(
		"mountain:lifecycle:phase",
		"MountainLifecyclePhase",
		Severity::Info,
		Privacy::Operational,
		&[
			Text(
				"lifecycle.phase",
				true,
				Privacy::Operational,
				"lifecycle.phase",
			),
			Text(
				"lifecycle.transition",
				true,
				Privacy::Operational,
				"lifecycle.transition",
			),
		],
	),
	// Mountain webview spans.
	Span(
		"webview.setHtml",
		"WebviewSetHTML",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("handle", true, Privacy::Identifier, "handle"),
			Text("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span(
		"webview.setOptions",
		"WebviewSetOptions",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("handle", true, Privacy::Identifier, "handle"),
			Text("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span(
		"webview.create",
		"WebviewCreate",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("viewType", true, Privacy::Operational, "viewType"),
			Text("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span(
		"webview.dispose",
		"WebviewDispose",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("handle", true, Privacy::Identifier, "handle"),
			Text("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span(
		"webview.reveal",
		"WebviewReveal",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("handle", true, Privacy::Identifier, "handle"),
			Text("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span(
		"webview.postMessage",
		"WebviewPostMessage",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("handle", true, Privacy::Identifier, "handle"),
			Text("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	// Mountain diagnostics events.
	Point(
		"mountain:diagnostics:set",
		"MountainDiagnosticsSet",
		Severity::Info,
		Privacy::Operational,
		&[
			Text(
				"diagnostics.owner",
				true,
				Privacy::Identifier,
				"diagnostics.owner",
			),
			Whole(
				"diagnostics.entries",
				true,
				Privacy::Operational,
				"diagnostics.entries",
			),
			Whole(
				"diagnostics.changed_uris",
				true,
				Privacy::Operational,
				"diagnostics.changed_uris",
			),
		],
	),
	Point(
		"mountain:diagnostics:cleared",
		"MountainDiagnosticsCleared",
		Severity::Info,
		Privacy::Operational,
		&[
			Text(
				"diagnostics.owner",
				true,
				Privacy::Identifier,
				"diagnostics.owner",
			),
			Whole(
				"diagnostics.cleared_uris",
				true,
				Privacy::Operational,
				"diagnostics.cleared_uris",
			),
		],
	),
	Point(
		"mountain:diagnostics:history",
		"MountainDiagnosticsHistory",
		Severity::Info,
		Privacy::Operational,
		&[Whole(
			"diagnostics.history_entries",
			true,
			Privacy::Operational,
			"diagnostics.history_entries",
		)],
	),
	Point(
		"mountain:diagnostics:suppressed",
		"MountainDiagnosticsSuppressed",
		Severity::Info,
		Privacy::Operational,
		&[Whole(
			"diagnostics.suppressed_markers",
			true,
			Privacy::Operational,
			"diagnostics.suppressed_markers",
		)],
	),
	Point(
		"mountain:diagnostics:export",
		"MountainDiagnosticsExport",
		Severity::Info,
		Privacy::Operational,
		&[
			Text(
				"diagnostics.export_format",
				true,
				Privacy::Operational,
				"diagnostics.export_format",
			),
			Whole(
				"diagnostics.export_resources",
				true,
				Privacy::Operational,
				"diagnostics.export_resources",
			),
		],
	),
	// Sidecar transport spans.
	Span(
		"ipc.sidecar.notify",
		"IPCSideCarNotify",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("sidecar", true, Privacy::Operational, "sidecar"),
			Text("method", true, Privacy::Operational, "method"),
			Text("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span(
		"ipc.sidecar.notify.batch",
		"IPCSideCarNotifyBatch",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("sidecar", true, Privacy::Operational, "sidecar"),
			Text("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	Span(
		"ipc.sidecar.request",
		"IPCSideCarRequest",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("sidecar", true, Privacy::Operational, "sidecar"),
			Text("method", true, Privacy::Operational, "method"),
			Text("outcome", true, Privacy::Operational, "outcome"),
		],
	),
	// Extension management spans.
	Span(
		"extensions:uninstall:noop-missing-id",
		"ExtensionsUninstallNoopMissingID",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span(
		"extensions:uninstall:ok",
		"ExtensionsUninstallOK",
		Severity::Info,
		Privacy::Operational,
		&[Text(
			"extension.identifier",
			true,
			Privacy::Identifier,
			"extension.identifier",
		)],
	),
	Span(
		"extensions:install:noop-missing-arg",
		"ExtensionsInstallNoopMissingArgument",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span(
		"extensions:install:noop-not-vsix",
		"ExtensionsInstallNoopNotVSIX",
		Severity::Info,
		Privacy::Operational,
		&[],
	),
	Span(
		"extensions:install:ok",
		"ExtensionsInstallOK",
		Severity::Info,
		Privacy::Operational,
		&[
			Text(
				"extension.identifier",
				true,
				Privacy::Identifier,
				"extension.identifier",
			),
			Text(
				"extension.version",
				true,
				Privacy::Operational,
				"extension.version",
			),
		],
	),
	// Update spans.
	Span(
		"update:apply",
		"UpdateApply",
		Severity::Info,
		Privacy::Operational,
		&[Text("update.stage", true, Privacy::Operational, "update.stage")],
	),
	Span(
		"update:check",
		"UpdateCheck",
		Severity::Info,
		Privacy::Operational,
		&[Text("update.stage", true, Privacy::Operational, "update.stage")],
	),
	Span(
		"update:download",
		"UpdateDownload",
		Severity::Info,
		Privacy::Operational,
		&[Text("update.stage", true, Privacy::Operational, "update.stage")],
	),
	// Extension host, tile, RPC and effect spans.
	// Wire id and attribute keys are frozen (`exthost` slug); the generated
	// variant and property constants carry the canonical full-word names.
	Span(
		"mountain:exthost:request",
		"MountainExtensionHostRequest",
		Severity::Info,
		Privacy::Operational,
		&[
			Text(
				"exthost.method",
				true,
				Privacy::Operational,
				"exthost.method",
			),
			Text(
				"exthost.outcome",
				true,
				Privacy::Operational,
				"exthost.outcome",
			),
		],
	),
	Span(
		"mountain:tile:dispatch",
		"MountainTileDispatch",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("tile.surface", true, Privacy::Operational, "tile.surface"),
			Text("tile.outcome", true, Privacy::Operational, "tile.outcome"),
		],
	),
	Span(
		"mountain:rpc:handler",
		"MountainRPCHandler",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("rpc.sidecar", true, Privacy::Operational, "rpc.sidecar"),
			Text("rpc.method", true, Privacy::Operational, "rpc.method"),
			Text("rpc.outcome", true, Privacy::Operational, "rpc.outcome"),
		],
	),
	Span(
		"mountain:track:effect",
		"MountainTrackEffect",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("track.method", true, Privacy::Operational, "track.method"),
			Text("track.outcome", true, Privacy::Operational, "track.outcome"),
		],
	),
	Point(
		"telemetry:publicLog",
		"TelemetryPublicLog",
		Severity::Info,
		Privacy::Operational,
		&[
			Text("event.name", true, Privacy::Operational, "event.name"),
			Text(
				"telemetry.source",
				true,
				Privacy::Operational,
				"telemetry.source",
			),
		],
	),
];

/// Closed table of `land:*` browser performance marks exported by Sky's OTel
/// bridge.
pub const MARKS:&[&str] = &[
	"land:bootstrap",
	"land:bootstrap:done",
	"land:bootstrap:error",
	"land:bootstrap:skipped-wind-disabled",
	"land:bootstrap:start",
	"land:browser:workbench:error",
	"land:browser:workbench:loaded",
	"land:browser:workbench:start",
	"land:browserproxy:preload:done",
	"land:browserproxy:preload:error",
	"land:browserproxy:preload:start",
	"land:browserproxy:proxy:installed",
	"land:browserproxy:proxy:probe",
	"land:browserproxy:workbench:error",
	"land:browserproxy:workbench:loaded",
	"land:browserproxy:workbench:start",
	"land:browsertest:preload:done",
	"land:browsertest:preload:error",
	"land:browsertest:preload:start",
	"land:browsertest:workbench:error",
	"land:browsertest:workbench:loaded",
	"land:browsertest:workbench:start",
	"land:bundled:browser:import",
	"land:bundled:browser:imported",
	"land:bundled:browser:start",
	"land:bundled:electron:disabled-mode-loaded",
	"land:bundled:electron:import",
	"land:bundled:electron:imported",
	"land:bundled:electron:skybridge:error",
	"land:bundled:electron:skybridge:installed",
	"land:bundled:electron:start",
	"land:bundled:electron:tauri-missing",
	"land:bundled:electron:tauri-resolved",
	"land:bundled:sessions:import",
	"land:bundled:sessions:imported",
	"land:bundled:sessions:start",
	"land:bundled:workbench:import",
	"land:bundled:workbench:imported",
	"land:bundled:workbench:start",
	"land:electron:skybridge:error",
	"land:electron:skybridge:installed",
	"land:mountain:phase:eventually",
	"land:mountain:phase:invoke-unavailable",
	"land:mountain:phase:restored",
	"land:mountain:phase:script:start",
	"land:mountain:preload",
	"land:mountain:preload:done",
	"land:mountain:preload:error",
	"land:mountain:preload:start",
	"land:mountain:workbench:error",
	"land:mountain:workbench:loaded",
	"land:mountain:workbench:start",
	"land:preload",
	"land:preload:done",
	"land:preload:error",
	"land:preload:start",
	"land:workbench:error",
	"land:workbench:import",
	"land:workbench:imported",
	"land:workbench:start",
];

/// Canonical generated variant name for one browser mark id.
pub fn MarkVariant(ID:&str) -> String {
	let mut Variant = String::from("Mark");

	for Segment in ID
		.trim_start_matches("land:")
		.split(|C| C == ':' || C == '-' || C == '.')
	{
		if Segment.is_empty() {
			continue;
		}

		Variant.push_str(&Word(Segment));
	}

	Variant
}

fn Word(Segment:&str) -> String {
	let Lower = Segment.to_ascii_lowercase();

	(match Lower.as_str() {
		"browserproxy" => "BrowserProxy",

		"browsertest" => "BrowserTest",

		"browser" => "Browser",

		"skybridge" => "SkyBridge",

		"workbench" => "Workbench",

		"preload" => "Preload",

		"electron" => "Electron",

		"bundled" => "Bundled",

		"sessions" => "Sessions",

		"mountain" => "Mountain",

		"bootstrap" => "Bootstrap",

		"installed" => "Installed",

		"disabled" => "Disabled",

		"missing" => "Missing",

		"resolved" => "Resolved",

		"skipped" => "Skipped",

		"eventually" => "Eventually",

		"unavailable" => "Unavailable",

		"restored" => "Restored",

		"imported" => "Imported",

		"loaded" => "Loaded",

		"import" => "Import",

		"start" => "Start",

		"done" => "Done",

		"error" => "Error",

		"proxy" => "Proxy",

		"probe" => "Probe",

		"phase" => "Phase",

		"script" => "Script",

		"invoke" => "Invoke",

		"wind" => "Wind",

		"mode" => "Mode",

		"tauri" => "Tauri",

		"check" => "Check",

		_ => {
			return {
				let mut Out = String::new();

				let mut First = true;

				for Part in Lower.split('_') {
					if Part.is_empty() {
						continue;
					}

					let mut Chars = Part.chars();

					if let Some(FirstChar) = Chars.next() {
						if First {
							Out.extend(FirstChar.to_uppercase());
						} else {
							Out.push(FirstChar);
						}

						First = false;

						Out.push_str(Chars.as_str());
					}
				}

				Out
			};
		},
	})
	.to_string()
}

/// Canonical generated constant name for a property key.
pub fn KeyVariant(Key:&str) -> String {
	let mut Out = String::new();

	for Part in Key.split(|C| C == '.' || C == '_' || C == '-') {
		if Part.is_empty() {
			continue;
		}

		let Lower = Part.to_ascii_lowercase();

		let Canonical = match Lower.as_str() {
			"ipc" => "IPC",

			"rpc" => "RPC",

			"uris" => "URIs",

			"id" => "ID",

			"os" => "OS",

			"pid" => "PID",

			"exthost" => "ExtHost",

			"sidecar" => "SideCar",

			_ => {
				let mut Chars = Lower.chars();

				let mut Word = String::new();

				if let Some(First) = Chars.next() {
					Word.extend(First.to_uppercase());

					Word.push_str(Chars.as_str());
				}

				Out.push_str(&Word);

				continue;
			},
		};

		Out.push_str(Canonical);
	}

	Out
}

/// Validate the authored schema itself; the build script refuses to emit on
/// `Err`.
pub fn Validate() -> Result<(), &'static str> {
	let mut IDs:Vec<&'static str> = Vec::new();

	let mut Variants:Vec<String> = Vec::new();

	for Each in EVENTS {
		if Each.ID.is_empty()
			|| Each.Variant.is_empty()
			|| Each.OTelName.is_empty()
			|| Each.OneDSName.is_empty()
		{
			return Err(
				"telemetry schema row has an empty id, variant or mapping name",
			);
		}

		if IDs.contains(&Each.ID) {
			return Err("telemetry schema has a duplicate event id");
		}

		IDs.push(Each.ID);

		if Variants.contains(&Each.Variant.to_string()) {
			return Err("telemetry schema has a duplicate event variant");
		}

		Variants.push(Each.Variant.to_string());

		if Each.Kind == EventKind::Mark {
			return Err(
				"telemetry schema events must not use the synthetic mark kind",
			);
		}

		if Each.ErrorSuffix && !Each.ID.contains("{command}") {
			return Err(
				"only the command-templated event may carry an error suffix",
			);
		}

		if Each.ID.contains('{')
			&& !Each.ID.contains("{tier}")
			&& !Each.ID.contains("{command}")
		{
			return Err(
				"telemetry schema template uses an unknown placeholder",
			);
		}

		let mut Keys:Vec<&'static str> = Vec::new();

		for Prop in Each.Properties {
			if Prop.Key.is_empty()
				|| Prop.OTelAttribute.is_empty()
				|| Prop.OneDSKey.is_empty()
			{
				return Err(
					"telemetry schema property has an empty key or mapping",
				);
			}

			if Prop.Key.contains(' ')
				|| Prop.OTelAttribute.contains(' ')
				|| Prop.OneDSKey.contains(' ')
			{
				return Err(
					"telemetry schema property key or mapping contains whitespace",
				);
			}

			if Keys.contains(&Prop.Key) {
				return Err(
					"telemetry schema event has a duplicate property key",
				);
			}

			Keys.push(Prop.Key);
		}
	}

	for ID in MARKS {
		if !ID.starts_with("land:") {
			return Err("telemetry schema browser mark must start with land:");
		}

		if IDs.contains(ID) {
			return Err("telemetry schema has a duplicate event or mark id");
		}

		IDs.push(ID);

		let Variant = MarkVariant(ID);

		if Variants.contains(&Variant) {
			return Err("telemetry schema has a duplicate mark variant");
		}

		Variants.push(Variant);
	}

	Ok(())
}

/// Resolve one exact or templated event id to its authored row.
pub fn Resolve(ID:&str) -> Option<&'static Event> {
	for Each in EVENTS {
		if !Each.ID.contains('{') && Each.ID == ID {
			return Some(Each);
		}
	}

	if ID.ends_with(":error") && ID.starts_with("land:mountain:ipc:") {
		if IsCommand(
			ID.trim_start_matches("land:mountain:ipc:")
				.trim_end_matches(":error"),
		) {
			return EVENTS.iter().find(|Each| Each.Variant == "MountainIPC");
		}
	}

	for Each in EVENTS {
		if Each.ID == "land:{tier}:session:start"
			|| Each.ID == "land:{tier}:error"
		{
			let Suffix = if Each.ID.ends_with("session:start") {
				":session:start"
			} else {
				":error"
			};

			if let Some(Tier) = ID
				.strip_prefix("land:")
				.and_then(|Rest| Rest.strip_suffix(Suffix))
			{
				if TIERS.contains(&Tier) {
					return Some(Each);
				}
			}
		}

		if Each.Variant == "MountainIPC" {
			if let Some(Command) = ID.strip_prefix("land:mountain:ipc:") {
				if !Command.ends_with(":error") && IsCommand(Command) {
					return Some(Each);
				}
			}
		}
	}

	None
}

fn IsCommand(Command:&str) -> bool {
	!Command.is_empty()
		&& Command.chars().all(|C| {
			C.is_ascii_alphanumeric()
				|| C == ':'
				|| C == '.'
				|| C == '_'
				|| C == '-'
		})
}

/// Resolve a browser mark id to its synthetic row.
pub fn ResolveMark(ID:&str) -> Option<&'static str> {
	MARKS.iter().find(|Each| **Each == ID).copied()
}

/// Validate a property set against a declared property table.
pub fn Validate_Properties(
	Declared:&[Property],

	Properties:&[(&str, &str)],
) -> Result<(), Refusal> {
	for (Key, Value) in Properties {
		let Some(Prop) = Declared.iter().find(|Each| Each.Key == *Key) else {
			return Err(Refusal::UnknownProperty);
		};

		match Prop.Type {
			PropertyType::String => {},

			PropertyType::Integer => {
				if Value.parse::<i64>().is_err() {
					return Err(Refusal::InvalidPropertyValue);
				}
			},

			PropertyType::Boolean => {
				if *Value != "true" && *Value != "false" {
					return Err(Refusal::InvalidPropertyValue);
				}
			},
		}
	}

	for Prop in Declared {
		if Prop.Required && !Properties.iter().any(|(Key, _)| *Key == Prop.Key)
		{
			return Err(Refusal::MissingProperty);
		}
	}

	Ok(())
}

/// Validate an event id and its property set against the schema.
pub fn Validate_Event(
	ID:&str,

	Properties:&[(&str, &str)],
) -> Result<(), Refusal> {
	if let Some(Row) = Resolve(ID) {
		return Validate_Properties(Row.Properties, Properties);
	}

	if let Some(Mark) = ResolveMark(ID) {
		return Validate_Properties(MarkProperties(Mark), Properties);
	}

	Err(Refusal::UnknownEvent)
}

/// OTel span name for a session-start event of one tier.
pub fn SessionStartName(Tier:&str) -> String {
	format!("land:{}:session:start", Tier)
}

/// OTel span name for an error event of one tier.
pub fn ErrorName(Tier:&str) -> String { format!("land:{}:error", Tier) }

/// OTel span name for one Mountain IPC invocation outcome.
pub fn IPCSpanName(Command:&str, Error:bool) -> String {
	match Error {
		true => format!("land:mountain:ipc:{}:error", Command),

		false => format!("land:mountain:ipc:{}", Command),
	}
}

/// FNV-1a 64-bit provenance digest over the canonical row text.
pub fn Digest() -> String {
	let mut Hash:u64 = 0xCBF29CE484222325;

	for Each in EVENTS {
		Feed(&mut Hash, Each.ID);

		Feed(&mut Hash, Each.Variant);

		Feed(&mut Hash, Each.Kind.AsStr());

		Feed(&mut Hash, Each.Severity.AsStr());

		Feed(&mut Hash, Each.Privacy.AsStr());

		Feed(&mut Hash, Each.OTelName);

		Feed(&mut Hash, Each.OneDSName);

		for Prop in Each.Properties {
			Feed(&mut Hash, Prop.Key);

			Feed(&mut Hash, Prop.Type.AsStr());

			Feed(
				&mut Hash,
				if Prop.Required { "required" } else { "optional" },
			);

			Feed(&mut Hash, Prop.Privacy.AsStr());

			Feed(&mut Hash, Prop.OTelAttribute);

			Feed(&mut Hash, Prop.OneDSKey);
		}
	}

	for ID in MARKS {
		Feed(&mut Hash, ID);

		for Prop in MarkProperties(ID) {
			Feed(&mut Hash, Prop.Key);

			Feed(&mut Hash, Prop.Type.AsStr());
		}
	}

	format!("{:016x}", Hash)
}

fn Feed(Hash:&mut u64, Text:&str) {
	for Byte in Text.as_bytes() {
		*Hash ^= *Byte as u64;

		*Hash = Hash.wrapping_mul(0x100000001B3);
	}

	*Hash ^= 0x1F;

	*Hash = Hash.wrapping_mul(0x100000001B3);
}

fn EscapeRust(Text:&str) -> String {
	Text.replace('\\', "\\\\").replace('"', "\\\"")
}

fn EscapeTypeScript(Text:&str) -> String {
	Text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn MarkRow(ID:&'static str) -> Event {
	Event {
		ID,

		Variant:"",

		Kind:EventKind::Mark,

		Severity:Severity::Info,

		Privacy:Privacy::Public,

		OTelName:ID,

		OneDSName:ID,

		ErrorSuffix:false,

		Properties:&[],
	}
}

/// Packed event and property columns shared by both generated projections.
struct Packed {
	Pool:Vec<String>,

	Event_ID:Vec<u16>,

	Event_Variant:Vec<u16>,

	Event_Kind:Vec<u16>,

	Event_Severity:Vec<u16>,

	Event_Privacy:Vec<u16>,

	Event_OTel:Vec<u16>,

	Event_OneDS:Vec<u16>,

	Event_Prop_Start:Vec<u16>,

	Prop_Key:Vec<u16>,

	Prop_Type:Vec<u16>,

	Prop_Required:Vec<u16>,

	Prop_Privacy:Vec<u16>,

	Prop_OTel:Vec<u16>,

	Prop_OneDS:Vec<u16>,

	Event_Count:usize,

	Property_Count:usize,
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern(Pool:&mut Vec<String>, Value:&str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| Each == Value) {
		return Index as u16;
	}

	Pool.push(Value.to_string());

	(Pool.len() - 1) as u16
}

/// Pack the authored events, marks and properties into one string pool and
/// parallel `u16` columns.
fn Pack() -> Packed {
	let mut Packed = Packed {
		Pool:Vec::new(),

		Event_ID:Vec::new(),

		Event_Variant:Vec::new(),

		Event_Kind:Vec::new(),

		Event_Severity:Vec::new(),

		Event_Privacy:Vec::new(),

		Event_OTel:Vec::new(),

		Event_OneDS:Vec::new(),

		Event_Prop_Start:Vec::new(),

		Prop_Key:Vec::new(),

		Prop_Type:Vec::new(),

		Prop_Required:Vec::new(),

		Prop_Privacy:Vec::new(),

		Prop_OTel:Vec::new(),

		Prop_OneDS:Vec::new(),

		Event_Count:0,

		Property_Count:0,
	};

	let Marks:Vec<Event> = MARKS.iter().map(|ID| MarkRow(ID)).collect();

	for (Offset, Each) in EVENTS.iter().chain(Marks.iter()).enumerate() {
		let Is_Mark = Offset >= EVENTS.len();

		let ID = Intern(&mut Packed.Pool, Each.ID);

		Packed.Event_ID.push(ID);

		let Variant_Text = if Is_Mark {
			MarkVariant(Each.ID)
		} else {
			Each.Variant.to_string()
		};

		let Variant = Intern(&mut Packed.Pool, &Variant_Text);

		Packed.Event_Variant.push(Variant);

		Packed.Event_Kind.push(match Each.Kind {
			EventKind::Span => 0,

			EventKind::Event => 1,

			EventKind::Mark => 2,
		});

		Packed.Event_Severity.push(match Each.Severity {
			Severity::Debug => 0,

			Severity::Info => 1,

			Severity::Warn => 2,

			Severity::Error => 3,
		});

		Packed.Event_Privacy.push(match Each.Privacy {
			Privacy::Public => 0,

			Privacy::Operational => 1,

			Privacy::Identifier => 2,

			Privacy::Sensitive => 3,
		});

		let OTel = Intern(&mut Packed.Pool, Each.OTelName);

		Packed.Event_OTel.push(OTel);

		let OneDS = Intern(&mut Packed.Pool, Each.OneDSName);

		Packed.Event_OneDS.push(OneDS);

		Packed.Event_Prop_Start.push(Packed.Prop_Key.len() as u16);

		let Properties =
			if Is_Mark { MarkProperties(Each.ID) } else { Each.Properties };

		for Prop in Properties {
			let Key = Intern(&mut Packed.Pool, Prop.Key);

			Packed.Prop_Key.push(Key);

			Packed.Prop_Type.push(match Prop.Type {
				PropertyType::String => 0,

				PropertyType::Integer => 1,

				PropertyType::Boolean => 2,
			});

			Packed.Prop_Required.push(if Prop.Required { 1 } else { 0 });

			Packed.Prop_Privacy.push(match Prop.Privacy {
				Privacy::Public => 0,

				Privacy::Operational => 1,

				Privacy::Identifier => 2,

				Privacy::Sensitive => 3,
			});

			let OTelAttribute = Intern(&mut Packed.Pool, Prop.OTelAttribute);

			Packed.Prop_OTel.push(OTelAttribute);

			let OneDSKey = Intern(&mut Packed.Pool, Prop.OneDSKey);

			Packed.Prop_OneDS.push(OneDSKey);
		}
	}

	Packed.Event_Prop_Start.push(Packed.Prop_Key.len() as u16);

	Packed.Event_Count = Packed.Event_ID.len();

	Packed.Property_Count = Packed.Prop_Key.len();

	Packed
}

/// Append one `&[&'static str]` pool declaration, one value per line.
fn Push_Pool(Out:&mut String, Name:&str, Values:&[String]) {
	let _ = write!(Out, "const {}:&[&'static str] = &[\n", Name);

	for Value in Values {
		let _ = write!(Out, "\t\"{}\",\n", EscapeRust(Value));
	}

	Out.push_str("];\n\n");
}

/// Append one `&[u16]` column declaration, sixteen values per line.
fn Push_Column(Out:&mut String, Name:&str, Values:&[u16]) {
	let _ = write!(Out, "const {}:&[u16] = &[\n", Name);

	for Chunk in Values.chunks(16) {
		let _ = write!(Out, "\t");

		for (Index, Each) in Chunk.iter().enumerate() {
			if Index > 0 {
				let _ = write!(Out, ", ");
			}

			let _ = write!(Out, "{}", Each);
		}

		let _ = write!(Out, ",\n");
	}

	Out.push_str("];\n\n");
}

/// Append one TypeScript string-pool declaration.
fn Push_TypeScript_Pool(Out:&mut String, Name:&str, Values:&[String]) {
	let _ = write!(Out, "const {} = [\n", Name);

	for Value in Values {
		let _ = write!(Out, "\t\"{}\",\n", EscapeTypeScript(Value));
	}

	Out.push_str("] as const;\n\n");
}

/// Render the checked-in Rust projection from the authored rows.
pub fn Render_Rust() -> String {
	let mut Out = String::new();

	Out.push_str("// @generated by Common::Telemetry::Schema from Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs; do not edit.\n");

	let _ = write!(Out, "// Schema version {} digest {}.\n", VERSION, Digest());

	Out.push_str("//! # Common::Generated::TelemetrySchema: generated typed telemetry events, constants and OTel/1DS mapping tables\n//!\n//! ## Contract\n//!\n//! - `Event` is the closed enum generated from `Telemetry::Schema::EVENTS` and `MARKS`.\n//! - `ID`, `OTelName`, `OneDSName`, `Severity`, `Privacy`, `Kind` and `Properties` project each authored row.\n//! - `From_Str` and `Resolve` map wire ids back to the closed enum; `From_Str` binary-searches the sorted static-id index `EVENT_STATIC`, and `Validate_Properties` rejects unknown properties, missing required properties and mistyped values.\n//! - `Keys`, `OTelAttributes` and `OneDSKeys` are the generated constants consumers pass instead of hand strings.\n//!\n//! ## Limits\n//!\n//! - Generated: edit the schema in `Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs` and rebuild Common.\n\n");

	let _ = write!(
		Out,
		"/// Schema version authored in `Telemetry::Schema`.\npub const SCHEMA_VERSION:&str = \"{}\";\n\n",
		VERSION
	);

	let _ = write!(
		Out,
		"/// FNV-1a 64-bit digest of the authored schema rows.\npub const SCHEMA_DIGEST:&str = \"{}\";\n\n",
		Digest()
	);

	Out.push_str("/// Owner of the authored rows.\npub const SCHEMA_OWNER:&str = \"Common::Telemetry::Schema\";\n\n");

	// Closed Event enum.
	Out.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum Event {\n");

	for Each in EVENTS {
		let _ = write!(Out, "\t{},\n\n", Each.Variant);
	}

	for ID in MARKS {
		let _ = write!(Out, "\t{},\n\n", MarkVariant(ID));
	}

	Out.push_str("}\n\n");

	Out.push_str("impl Event {\n\t/// Every generated event in authored order.\n\tpub const ALL:&'static [Event] = &[\n");

	for Each in EVENTS {
		let _ = write!(Out, "\t\tEvent::{},\n", Each.Variant);
	}

	for ID in MARKS {
		let _ = write!(Out, "\t\tEvent::{},\n", MarkVariant(ID));
	}

	Out.push_str("\t];\n\n");

	// Pack the rows once; the accessors, property slices and mapping table all
	// read the same shared string pool and parallel u16 columns.
	let Packed = Pack();

	let Event_Count = Packed.Event_Count;

	let Property_Count = Packed.Property_Count;

	let mut Static_Order:Vec<u16> = (0..Event_Count as u16)
		.filter(|Index| {
			!Packed.Pool[Packed.Event_ID[*Index as usize] as usize]
				.contains('{')
		})
		.collect();

	Static_Order.sort_by(|Left, Right| {
		Packed.Pool[Packed.Event_ID[*Left as usize] as usize]
			.cmp(&Packed.Pool[Packed.Event_ID[*Right as usize] as usize])
	});

	// ID
	Out.push_str("\t/// Stable wire event id (templates keep their `{tier}` or `{command}` placeholder).\n\tpub fn ID(self) -> &'static str {\n\t\tSTRINGS[EVENT_ID[self as usize] as usize]\n\t}\n\n");

	// Variant
	Out.push_str("\t/// Generated Rust/TS variant name.\n\tpub fn Variant(self) -> &'static str {\n\t\tSTRINGS[EVENT_VARIANT[self as usize] as usize]\n\t}\n\n");

	// Kind
	Out.push_str("\t/// Emitted record kind.\n\tpub fn Kind(self) -> crate::Telemetry::Schema::EventKind {\n\t\tKind_Of(EVENT_KIND[self as usize])\n\t}\n\n");

	// Severity
	Out.push_str("\t/// Authored severity class.\n\tpub fn Severity(self) -> crate::Telemetry::Schema::Severity {\n\t\tSeverity_Of(EVENT_SEVERITY[self as usize])\n\t}\n\n");

	// Privacy
	Out.push_str("\t/// Authored privacy class.\n\tpub fn Privacy(self) -> crate::Telemetry::Schema::Privacy {\n\t\tPrivacy_Of(EVENT_PRIVACY[self as usize])\n\t}\n\n");

	// OTelName
	Out.push_str("\t/// OTel span name projected from the row.\n\tpub fn OTelName(self) -> &'static str {\n\t\tSTRINGS[EVENT_OTEL[self as usize] as usize]\n\t}\n\n");

	// OneDSName
	Out.push_str("\t/// 1DS event name projected from the row.\n\tpub fn OneDSName(self) -> &'static str {\n\t\tSTRINGS[EVENT_ONEDS[self as usize] as usize]\n\t}\n\n");

	// Properties
	Out.push_str("\t/// Declared typed properties for the row.\n\tpub fn Properties(self) -> &'static [crate::Telemetry::Schema::Property] {\n\t\tlet Index = self as usize;\n\t\tlet Start = EVENT_PROP_START[Index] as usize;\n\t\tlet End = EVENT_PROP_START[Index + 1] as usize;\n\t\t&PROPERTIES[Start..End]\n\t}\n\n");

	// From_Str
	Out.push_str("\t/// Resolve one exact static wire id; templated ids use `Resolve`.\n\tpub fn From_Str(ID:&str) -> Option<Event> {\n\t\tlet mut Low = 0usize;\n\t\tlet mut High = EVENT_STATIC.len();\n\t\twhile Low < High {\n\t\t\tlet Middle = (Low + High) / 2;\n\t\t\tlet Index = EVENT_STATIC[Middle] as usize;\n\t\t\tlet Wire = STRINGS[EVENT_ID[Index] as usize];\n\t\t\tif Wire == ID {\n\t\t\t\treturn Some(Self::ALL[Index]);\n\t\t\t}\n\t\t\tif Wire < ID {\n\t\t\t\tLow = Middle + 1;\n\t\t\t} else {\n\t\t\t\tHigh = Middle;\n\t\t\t}\n\t\t}\n\t\tNone\n\t}\n\n");

	// Resolve
	Out.push_str("\t/// Resolve a static or templated wire id to its authored row.\n\tpub fn Resolve(ID:&str) -> Option<Event> {\n\t\tif let Some(Found) = Self::From_Str(ID) {\n\t\t\treturn Some(Found);\n\t\t}\n\n\t\tlet Row = crate::Telemetry::Schema::Resolve(ID)?;\n\n\t\tmatch Row.Variant {\n\t\t\t\"SessionStart\" => Some(Event::SessionStart),\n\t\t\t\"Error\" => Some(Event::Error),\n\t\t\t\"MountainIPC\" => Some(Event::MountainIPC),\n\t\t\t_ => None,\n\t\t}\n\t}\n\n");

	// Validate_Properties
	Out.push_str("\t/// Validate a property set against this row; unknown, missing required and mistyped values are refused.\n\tpub fn Validate_Properties(self, Properties:&[(&str, &str)]) -> Result<(), crate::Telemetry::Schema::Refusal> {\n\t\tcrate::Telemetry::Schema::Validate_Properties(self.Properties(), Properties)\n\t}\n}\n\n");

	// Shared string pool and packed event/property columns.
	Push_Pool(&mut Out, "STRINGS", &Packed.Pool);

	Push_Column(&mut Out, "EVENT_ID", &Packed.Event_ID);

	Push_Column(&mut Out, "EVENT_STATIC", &Static_Order);

	Push_Column(&mut Out, "EVENT_VARIANT", &Packed.Event_Variant);

	Push_Column(&mut Out, "EVENT_KIND", &Packed.Event_Kind);

	Push_Column(&mut Out, "EVENT_SEVERITY", &Packed.Event_Severity);

	Push_Column(&mut Out, "EVENT_PRIVACY", &Packed.Event_Privacy);

	Push_Column(&mut Out, "EVENT_OTEL", &Packed.Event_OTel);

	Push_Column(&mut Out, "EVENT_ONEDS", &Packed.Event_OneDS);

	Push_Column(&mut Out, "EVENT_PROP_START", &Packed.Event_Prop_Start);

	Push_Column(&mut Out, "PROP_KEY", &Packed.Prop_Key);

	Push_Column(&mut Out, "PROP_TYPE", &Packed.Prop_Type);

	Push_Column(&mut Out, "PROP_REQUIRED", &Packed.Prop_Required);

	Push_Column(&mut Out, "PROP_PRIVACY", &Packed.Prop_Privacy);

	Push_Column(&mut Out, "PROP_OTEL", &Packed.Prop_OTel);

	Push_Column(&mut Out, "PROP_ONEDS", &Packed.Prop_OneDS);

	Out.push_str("const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	Out.push_str("const fn Kind_Of(Code:u16) -> crate::Telemetry::Schema::EventKind {\n\tmatch Code {\n\t\t0 => crate::Telemetry::Schema::EventKind::Span,\n\t\t1 => crate::Telemetry::Schema::EventKind::Event,\n\t\t_ => crate::Telemetry::Schema::EventKind::Mark,\n\t}\n}\n\n");

	Out.push_str("const fn Severity_Of(Code:u16) -> crate::Telemetry::Schema::Severity {\n\tmatch Code {\n\t\t0 => crate::Telemetry::Schema::Severity::Debug,\n\t\t1 => crate::Telemetry::Schema::Severity::Info,\n\t\t2 => crate::Telemetry::Schema::Severity::Warn,\n\t\t_ => crate::Telemetry::Schema::Severity::Error,\n\t}\n}\n\n");

	Out.push_str("const fn Privacy_Of(Code:u16) -> crate::Telemetry::Schema::Privacy {\n\tmatch Code {\n\t\t0 => crate::Telemetry::Schema::Privacy::Public,\n\t\t1 => crate::Telemetry::Schema::Privacy::Operational,\n\t\t2 => crate::Telemetry::Schema::Privacy::Identifier,\n\t\t_ => crate::Telemetry::Schema::Privacy::Sensitive,\n\t}\n}\n\n");

	Out.push_str("const fn Property_Type_Of(Code:u16) -> crate::Telemetry::Schema::PropertyType {\n\tmatch Code {\n\t\t0 => crate::Telemetry::Schema::PropertyType::String,\n\t\t1 => crate::Telemetry::Schema::PropertyType::Integer,\n\t\t_ => crate::Telemetry::Schema::PropertyType::Boolean,\n\t}\n}\n\n");

	let _ = write!(
		Out,
		"const fn Build_Properties() -> [crate::Telemetry::Schema::Property; {Property_Count}] {{\n\tlet mut Rows:[crate::Telemetry::Schema::Property; {Property_Count}] = [crate::Telemetry::Schema::Property {{\n\t\tKey:\"\",\n\t\tType:crate::Telemetry::Schema::PropertyType::String,\n\t\tRequired:false,\n\t\tPrivacy:crate::Telemetry::Schema::Privacy::Public,\n\t\tOTelAttribute:\"\",\n\t\tOneDSKey:\"\",\n\t}}; {Property_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Property_Count} {{\n\t\tRows[Index] = crate::Telemetry::Schema::Property {{\n\t\t\tKey:Text(STRINGS, PROP_KEY, Index),\n\t\t\tType:Property_Type_Of(PROP_TYPE[Index]),\n\t\t\tRequired:PROP_REQUIRED[Index] != 0,\n\t\t\tPrivacy:Privacy_Of(PROP_PRIVACY[Index]),\n\t\t\tOTelAttribute:Text(STRINGS, PROP_OTEL, Index),\n\t\t\tOneDSKey:Text(STRINGS, PROP_ONEDS, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Out.push_str("const PROPERTIES:&[crate::Telemetry::Schema::Property] = &Build_Properties();\n\n");

	// Keys constants (deduped).
	let mut SeenKeys:Vec<&'static str> = Vec::new();

	let mut KeyConsts:Vec<(String, &'static str)> = Vec::new();

	for Each in EVENTS {
		for Prop in Each.Properties {
			if !SeenKeys.contains(&Prop.Key) {
				SeenKeys.push(Prop.Key);

				KeyConsts.push((KeyVariant(Prop.Key), Prop.Key));
			}
		}
	}

	for ID in MARKS {
		for Prop in MarkProperties(ID) {
			if !SeenKeys.contains(&Prop.Key) {
				SeenKeys.push(Prop.Key);

				KeyConsts.push((KeyVariant(Prop.Key), Prop.Key));
			}
		}
	}

	KeyConsts.sort_by(|A, B| A.0.cmp(&B.0));

	Out.push_str("/// Generated property-key constants; pass these instead of hand strings.\npub mod Keys {\n");

	for (Const, Key) in &KeyConsts {
		let _ = write!(
			Out,
			"\tpub const {}:&str = \"{}\";\n",
			Const,
			EscapeRust(Key)
		);
	}

	Out.push_str("}\n\n");

	// OTel attribute constants.
	let mut SeenAttrs:Vec<&'static str> = Vec::new();

	let mut AttrConsts:Vec<(String, &'static str)> = Vec::new();

	for Each in EVENTS {
		for Prop in Each.Properties {
			if !SeenAttrs.contains(&Prop.OTelAttribute) {
				SeenAttrs.push(Prop.OTelAttribute);

				AttrConsts
					.push((KeyVariant(Prop.OTelAttribute), Prop.OTelAttribute));
			}
		}
	}

	for ID in MARKS {
		for Prop in MarkProperties(ID) {
			if !SeenAttrs.contains(&Prop.OTelAttribute) {
				SeenAttrs.push(Prop.OTelAttribute);

				AttrConsts
					.push((KeyVariant(Prop.OTelAttribute), Prop.OTelAttribute));
			}
		}
	}

	AttrConsts.sort_by(|A, B| A.0.cmp(&B.0));

	Out.push_str("/// Generated OTel attribute-name constants; pass these instead of hand strings.\npub mod OTelAttributes {\n");

	for (Const, Attr) in &AttrConsts {
		let _ = write!(
			Out,
			"\tpub const {}:&str = \"{}\";\n",
			Const,
			EscapeRust(Attr)
		);
	}

	Out.push_str("}\n\n");

	// OneDS key constants.
	let mut SeenOneDS:Vec<&'static str> = Vec::new();

	let mut OneDSConsts:Vec<(String, &'static str)> = Vec::new();

	for Each in EVENTS {
		for Prop in Each.Properties {
			if !SeenOneDS.contains(&Prop.OneDSKey) {
				SeenOneDS.push(Prop.OneDSKey);

				OneDSConsts.push((KeyVariant(Prop.OneDSKey), Prop.OneDSKey));
			}
		}
	}

	for ID in MARKS {
		for Prop in MarkProperties(ID) {
			if !SeenOneDS.contains(&Prop.OneDSKey) {
				SeenOneDS.push(Prop.OneDSKey);

				OneDSConsts.push((KeyVariant(Prop.OneDSKey), Prop.OneDSKey));
			}
		}
	}

	OneDSConsts.sort_by(|A, B| A.0.cmp(&B.0));

	Out.push_str("/// Generated 1DS property-key constants; pass these instead of hand strings.\npub mod OneDSKeys {\n");

	for (Const, Key) in &OneDSConsts {
		let _ = write!(
			Out,
			"\tpub const {}:&str = \"{}\";\n",
			Const,
			EscapeRust(Key)
		);
	}

	Out.push_str("}\n\n");

	// Mapping table, built from the same packed columns.
	Out.push_str("/// One row of the generated OTel / 1DS mapping table.\n#[derive(Clone, Copy, Debug)]\npub struct Mapping {\n\tpub Event:Event,\n\tpub Kind:&'static str,\n\tpub Severity:&'static str,\n\tpub Privacy:&'static str,\n\tpub OTelName:&'static str,\n\tpub OneDSName:&'static str,\n\tpub OTelAttributes:&'static [(&'static str, &'static str)],\n\tpub OneDSKeys:&'static [(&'static str, &'static str)],\n}\n\n");

	let _ = write!(
		Out,
		"const fn Build_Pairs(Left:&[u16], Right:&[u16]) -> [(&'static str, &'static str); {Property_Count}] {{\n\tlet mut Out:[(&'static str, &'static str); {Property_Count}] = [(\"\", \"\"); {Property_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Property_Count} {{\n\t\tOut[Index] = (Text(STRINGS, Left, Index), Text(STRINGS, Right, Index));\n\n\t\tIndex += 1;\n\t}}\n\n\tOut\n}}\n\n"
	);

	Out.push_str("const OTEL_PAIRS:&[(&'static str, &'static str)] = &Build_Pairs(PROP_KEY, PROP_OTEL);\n\nconst ONEDS_PAIRS:&[(&'static str, &'static str)] = &Build_Pairs(PROP_KEY, PROP_ONEDS);\n\n");

	Out.push_str("const fn Kind_Word(Code:u16) -> &'static str {\n\tmatch Code {\n\t\t0 => \"span\",\n\t\t1 => \"event\",\n\t\t_ => \"mark\",\n\t}\n}\n\nconst fn Severity_Word(Code:u16) -> &'static str {\n\tmatch Code {\n\t\t0 => \"debug\",\n\t\t1 => \"info\",\n\t\t2 => \"warn\",\n\t\t_ => \"error\",\n\t}\n}\n\nconst fn Privacy_Word(Code:u16) -> &'static str {\n\tmatch Code {\n\t\t0 => \"public\",\n\t\t1 => \"operational\",\n\t\t2 => \"identifier\",\n\t\t_ => \"sensitive\",\n\t}\n}\n\n");

	let First = EVENTS[0].Variant;

	let _ = write!(
		Out,
		"const fn Build_Mappings() -> [Mapping; {Event_Count}] {{\n\tlet mut Rows:[Mapping; {Event_Count}] = [Mapping {{ Event:Event::{First}, Kind:\"\", Severity:\"\", Privacy:\"\", OTelName:\"\", OneDSName:\"\", OTelAttributes:&[], OneDSKeys:&[] }}; {Event_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Event_Count} {{\n\t\tlet Start = EVENT_PROP_START[Index] as usize;\n\n\t\tlet End = EVENT_PROP_START[Index + 1] as usize;\n\n\t\tRows[Index] = Mapping {{\n\t\t\tEvent:Event::ALL[Index],\n\t\t\tKind:Kind_Word(EVENT_KIND[Index]),\n\t\t\tSeverity:Severity_Word(EVENT_SEVERITY[Index]),\n\t\t\tPrivacy:Privacy_Word(EVENT_PRIVACY[Index]),\n\t\t\tOTelName:Text(STRINGS, EVENT_OTEL, Index),\n\t\t\tOneDSName:Text(STRINGS, EVENT_ONEDS, Index),\n\t\t\tOTelAttributes:OTEL_PAIRS.split_at(Start).1.split_at(End - Start).0,\n\t\t\tOneDSKeys:ONEDS_PAIRS.split_at(Start).1.split_at(End - Start).0,\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Out.push_str("/// Closed OTel and 1DS mapping table for every generated event.\npub const MAPPINGS:&[Mapping] = &Build_Mappings();\n\n");

	// Dynamic name helpers.
	Out.push_str("/// OTel span name for a session-start event of one tier.\npub fn SessionStartName(Tier:&str) -> String {\n\tcrate::Telemetry::Schema::SessionStartName(Tier)\n}\n\n");

	Out.push_str("/// OTel span name for an error event of one tier.\npub fn ErrorName(Tier:&str) -> String {\n\tcrate::Telemetry::Schema::ErrorName(Tier)\n}\n\n");

	Out.push_str("/// OTel span name for one Mountain IPC invocation outcome.\npub fn IPCSpanName(Command:&str, Error:bool) -> String {\n\tcrate::Telemetry::Schema::IPCSpanName(Command, Error)\n}\n\n");

	Out.push_str("/// Validate one wire event id and its properties against the schema.\npub fn Validate_Event(ID:&str, Properties:&[(&str, &str)]) -> Result<(), crate::Telemetry::Schema::Refusal> {\n\tcrate::Telemetry::Schema::Validate_Event(ID, Properties)\n}\n\n");

	Out
}

/// Render the compact TypeScript event and property constants projection.
pub fn Render_TypeScript_Constants() -> String {
	let mut Out = String::new();

	Out.push_str("// @generated by Common::Telemetry::Schema from Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs; do not edit.\n");

	let _ = write!(Out, "// Schema version {} digest {}.\n", VERSION, Digest());

	Out.push_str("/**\n * # Common/TypeScript/Generated/TelemetrySchema/Constants.ts: generated telemetry event and property constants.\n *\n * @module Common/TypeScript/Generated/TelemetrySchema/Constants\n *\n * ## Contract\n *\n * - `TelemetryEvents` maps generated variant names to wire event ids; `TelemetryAttributes` and `TelemetryOneDSKeys` are the generated property constants.\n * - The main `TelemetrySchema.ts` projection re-exports this module so existing consumers keep one import path; consumers that only need event or attribute constants import this compact module directly.\n *\n * ## Limits\n *\n * - Generated: edit the schema in `Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs` and rebuild Common.\n */\n\n");

	let _ = write!(
		Out,
		"export const TelemetrySchemaVersion = \"{}\" as const;\n\n",
		VERSION
	);

	let _ = write!(
		Out,
		"export const TelemetrySchemaDigest = \"{}\" as const;\n\n",
		Digest()
	);

	// Events constants object.
	Out.push_str("export const TelemetryEvents = {\n");

	for Each in EVENTS {
		let _ = write!(
			Out,
			"\t{}: \"{}\",\n",
			Each.Variant,
			EscapeTypeScript(Each.ID)
		);
	}

	for ID in MARKS {
		let _ = write!(
			Out,
			"\t{}: \"{}\",\n",
			MarkVariant(ID),
			EscapeTypeScript(ID)
		);
	}

	Out.push_str("} as const;\n\n");

	Out.push_str("export type TelemetryEventName = (typeof TelemetryEvents)[keyof typeof TelemetryEvents];\n\n");

	// Property constants.
	let mut SeenKeys:Vec<&'static str> = Vec::new();

	let mut KeyConsts:Vec<(String, &'static str)> = Vec::new();

	for Each in EVENTS {
		for Prop in Each.Properties {
			if !SeenKeys.contains(&Prop.Key) {
				SeenKeys.push(Prop.Key);

				KeyConsts.push((KeyVariant(Prop.Key), Prop.Key));
			}
		}
	}

	for ID in MARKS {
		for Prop in MarkProperties(ID) {
			if !SeenKeys.contains(&Prop.Key) {
				SeenKeys.push(Prop.Key);

				KeyConsts.push((KeyVariant(Prop.Key), Prop.Key));
			}
		}
	}

	KeyConsts.sort_by(|A, B| A.0.cmp(&B.0));

	Out.push_str("export const TelemetryAttributes = {\n");

	for (Const, Key) in &KeyConsts {
		let _ = write!(Out, "\t{}: \"{}\",\n", Const, EscapeTypeScript(Key));
	}

	Out.push_str("} as const;\n\n");

	let mut SeenOneDS:Vec<&'static str> = Vec::new();

	let mut OneDSConsts:Vec<(String, &'static str)> = Vec::new();

	for Each in EVENTS {
		for Prop in Each.Properties {
			if !SeenOneDS.contains(&Prop.OneDSKey) {
				SeenOneDS.push(Prop.OneDSKey);

				OneDSConsts.push((KeyVariant(Prop.OneDSKey), Prop.OneDSKey));
			}
		}
	}

	for ID in MARKS {
		for Prop in MarkProperties(ID) {
			if !SeenOneDS.contains(&Prop.OneDSKey) {
				SeenOneDS.push(Prop.OneDSKey);

				OneDSConsts.push((KeyVariant(Prop.OneDSKey), Prop.OneDSKey));
			}
		}
	}

	OneDSConsts.sort_by(|A, B| A.0.cmp(&B.0));

	Out.push_str("export const TelemetryOneDSKeys = {\n");

	for (Const, Key) in &OneDSConsts {
		let _ = write!(Out, "\t{}: \"{}\",\n", Const, EscapeTypeScript(Key));
	}

	Out.push_str("} as const;\n\n");

	Out
}

/// Render the checked-in TypeScript projection from the authored rows.
pub fn Render_TypeScript() -> String {
	let mut Out = String::new();

	Out.push_str("// @generated by Common::Telemetry::Schema from Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs; do not edit.\n");

	let _ = write!(Out, "// Schema version {} digest {}.\n", VERSION, Digest());

	Out.push_str("/**\n * # Common/TypeScript/Generated/TelemetrySchema.ts: generated typed telemetry event constructors and OTel/1DS mapping tables.\n *\n * @module Common/TypeScript/Generated/TelemetrySchema\n *\n * ## Contract\n *\n * - `TelemetryEvents`, `TelemetryAttributes`, `TelemetryOneDSKeys`, `TelemetrySchemaVersion` and `TelemetrySchemaDigest` live in `TelemetrySchema/Constants.ts` and are re-exported here for existing consumers.\n * - `TelemetryEventTable` and `TelemetryMappings` project every authored row.\n * - `ResolveTelemetryEvent`, `ValidateTelemetryEvent` and `CreateTelemetryEvent` accept only schema events and declared properties; unknown events, unknown properties, missing required properties and mistyped values are refused.\n * - `TelemetrySessionStartName`, `TelemetryErrorName` and `TelemetryIPCSpanName` build the templated OTel names.\n *\n * ## Limits\n *\n * - Generated: edit the schema in `Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs` and rebuild Common.\n */\n\n");

	Out.push_str("import type { TelemetryEventName } from \"./TelemetrySchema/Constants.js\";\n\n");

	Out.push_str("export * from \"./TelemetrySchema/Constants.js\";\n\n");

	// Types.
	// Types.
	Out.push_str("export interface TelemetryPropertyDefinition {\n\treadonly Key: string;\n\treadonly Type: \"string\" | \"integer\" | \"boolean\";\n\treadonly Required: boolean;\n\treadonly Privacy: \"public\" | \"operational\" | \"identifier\" | \"sensitive\";\n\treadonly OTelAttribute: string;\n\treadonly OneDSKey: string;\n}\n\n");

	Out.push_str("export interface TelemetryEventDefinition {\n\treadonly ID: string;\n\treadonly Variant: string;\n\treadonly Kind: \"span\" | \"event\" | \"mark\";\n\treadonly Severity: \"debug\" | \"info\" | \"warn\" | \"error\";\n\treadonly Privacy: \"public\" | \"operational\" | \"identifier\" | \"sensitive\";\n\treadonly OTelName: string;\n\treadonly OneDSName: string;\n\treadonly Properties: readonly TelemetryPropertyDefinition[];\n}\n\n");

	Out.push_str("export interface TelemetryMapping {\n\treadonly Event: string;\n\treadonly Kind: string;\n\treadonly Severity: string;\n\treadonly Privacy: string;\n\treadonly OTelName: string;\n\treadonly OneDSName: string;\n\treadonly OTelAttributes: readonly (readonly [string, string])[];\n\treadonly OneDSKeys: readonly (readonly [string, string])[];\n}\n\n");

	Out.push_str("export type TelemetryValidation = { readonly Ok: true; readonly Event: TelemetryEventDefinition } | { readonly Ok: false; readonly Refusal: \"unknown-event\" | \"unknown-property\" | \"missing-property\" | \"invalid-property-value\" };\n\n");

	// Compact rows: one shared string pool plus positional columns; the event
	// table and mapping table are decoded from the same packed data.
	let Packed = Pack();

	let mut Static_Order:Vec<u16> = (0..Packed.Event_Count as u16)
		.filter(|Index| {
			!Packed.Pool[Packed.Event_ID[*Index as usize] as usize]
				.contains('{')
		})
		.collect();

	Static_Order.sort_by(|Left, Right| {
		Packed.Pool[Packed.Event_ID[*Left as usize] as usize]
			.cmp(&Packed.Pool[Packed.Event_ID[*Right as usize] as usize])
	});

	Push_TypeScript_Pool(&mut Out, "TelemetryStrings", &Packed.Pool);

	Out.push_str("const TelemetryKinds = [\"span\", \"event\", \"mark\"] as const;\n\nconst TelemetrySeverities = [\"debug\", \"info\", \"warn\", \"error\"] as const;\n\nconst TelemetryPrivacies = [\"public\", \"operational\", \"identifier\", \"sensitive\"] as const;\n\nconst TelemetryPropertyTypes = [\"string\", \"integer\", \"boolean\"] as const;\n\n");

	Out.push_str("const TelemetryPropertyColumns: readonly (readonly [number, number, number, number, number, number])[] = [\n");

	for Index in 0..Packed.Property_Count {
		let _ = write!(
			Out,
			"\t[{}, {}, {}, {}, {}, {}],\n",
			Packed.Prop_Key[Index],
			Packed.Prop_Type[Index],
			Packed.Prop_Required[Index],
			Packed.Prop_Privacy[Index],
			Packed.Prop_OTel[Index],
			Packed.Prop_OneDS[Index]
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("const TelemetryPropertyTable: readonly TelemetryPropertyDefinition[] = TelemetryPropertyColumns.map((Row) => ({\n\tKey: TelemetryStrings[Row[0]]!,\n\tType: TelemetryPropertyTypes[Row[1]]!,\n\tRequired: Row[2] === 1,\n\tPrivacy: TelemetryPrivacies[Row[3]]!,\n\tOTelAttribute: TelemetryStrings[Row[4]]!,\n\tOneDSKey: TelemetryStrings[Row[5]]!,\n}));\n\n");

	Out.push_str("const TelemetryEventColumns: readonly (readonly [number, number, number, number, number, number, number, number])[] = [\n");

	for Index in 0..Packed.Event_Count {
		let _ = write!(
			Out,
			"\t[{}, {}, {}, {}, {}, {}, {}, {}],\n",
			Packed.Event_ID[Index],
			Packed.Event_Variant[Index],
			Packed.Event_Kind[Index],
			Packed.Event_Severity[Index],
			Packed.Event_Privacy[Index],
			Packed.Event_OTel[Index],
			Packed.Event_OneDS[Index],
			Packed.Event_Prop_Start[Index]
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("const TelemetryStaticOrder: readonly number[] = [\n");

	for Index in &Static_Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n");

	Out.push_str("export const TelemetryEventTable: readonly TelemetryEventDefinition[] = TelemetryEventColumns.map((Row, Index) => {\n\tconst End = Index + 1 < TelemetryEventColumns.length ? TelemetryEventColumns[Index + 1]![7] : TelemetryPropertyTable.length;\n\n\treturn {\n\t\tID: TelemetryStrings[Row[0]]!,\n\t\tVariant: TelemetryStrings[Row[1]]!,\n\t\tKind: TelemetryKinds[Row[2]]!,\n\t\tSeverity: TelemetrySeverities[Row[3]]!,\n\t\tPrivacy: TelemetryPrivacies[Row[4]]!,\n\t\tOTelName: TelemetryStrings[Row[5]]!,\n\t\tOneDSName: TelemetryStrings[Row[6]]!,\n\t\tProperties: TelemetryPropertyTable.slice(Row[7], End),\n\t};\n});\n\n");

	Out.push_str("export const TelemetryMappings: readonly TelemetryMapping[] = TelemetryEventTable.map((Each) => ({\n\tEvent: Each.Variant,\n\tKind: Each.Kind,\n\tSeverity: Each.Severity,\n\tPrivacy: Each.Privacy,\n\tOTelName: Each.OTelName,\n\tOneDSName: Each.OneDSName,\n\tOTelAttributes: Each.Properties.map((Prop) => [Prop.Key, Prop.OTelAttribute] as const),\n\tOneDSKeys: Each.Properties.map((Prop) => [Prop.Key, Prop.OneDSKey] as const),\n}));\n\n");

	// Functions.
	Out.push_str("const Tiers = [\"mountain\", \"air\", \"echo\", \"rest\", \"grove\", \"mist\", \"sidecar\", \"common\"] as const;\n\n");

	Out.push_str("const IsCommand = (Command: string): boolean => Command.length > 0 && /^[A-Za-z0-9_.:-]+$/.test(Command);\n\n");

	Out.push_str("export function ResolveTelemetryEvent(Name: string): TelemetryEventDefinition | undefined {\n\tlet Low = 0;\n\tlet High = TelemetryStaticOrder.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >>> 1;\n\t\tconst Row = TelemetryEventTable[TelemetryStaticOrder[Middle]!]!;\n\t\tif (Row.ID === Name) return Row;\n\t\tif (Row.ID < Name) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\n\tif (Name.startsWith(\"land:mountain:ipc:\")) {\n\t\tconst Tail = Name.slice(\"land:mountain:ipc:\".length);\n\n\t\tconst Command = Tail.endsWith(\":error\") ? Tail.slice(0, -\":error\".length) : Tail;\n\n\t\tif (IsCommand(Command)) return TelemetryEventTable.find((Each) => Each.Variant === \"MountainIPC\");\n\t}\n\n\tfor (const Suffix of [\":session:start\", \":error\"]) {\n\t\tif (Name.startsWith(\"land:\") && Name.endsWith(Suffix)) {\n\t\t\tconst Tier = Name.slice(\"land:\".length, -Suffix.length);\n\n\t\t\tif ((Tiers as readonly string[]).includes(Tier)) {\n\t\t\t\treturn TelemetryEventTable.find((Each) => Each.ID === `land:{tier}${Suffix}`);\n\t\t\t}\n\t\t}\n\t}\n\n\treturn undefined;\n}\n\n");

	Out.push_str("export function ValidateTelemetryEvent(Name: string, Properties: Record<string, string> = {}): TelemetryValidation {\n\tconst Event = ResolveTelemetryEvent(Name);\n\n\tif (!Event) return { Ok: false, Refusal: \"unknown-event\" };\n\n\tfor (const [Key, Value] of Object.entries(Properties)) {\n\t\tconst Prop = Event.Properties.find((Each) => Each.Key === Key);\n\n\t\tif (!Prop) return { Ok: false, Refusal: \"unknown-property\" };\n\n\t\tif (Prop.Type === \"integer\" && !/^-?[0-9]+$/.test(Value)) return { Ok: false, Refusal: \"invalid-property-value\" };\n\n\t\tif (Prop.Type === \"boolean\" && Value !== \"true\" && Value !== \"false\") return { Ok: false, Refusal: \"invalid-property-value\" };\n\t}\n\n\tfor (const Prop of Event.Properties) {\n\t\tif (Prop.Required && !(Prop.Key in Properties)) return { Ok: false, Refusal: \"missing-property\" };\n\t}\n\n\treturn { Ok: true, Event };\n}\n\n");

	Out.push_str("export function CreateTelemetryEvent(Name: TelemetryEventName | string, Properties: Record<string, string> = {}): TelemetryEventDefinition {\n\tconst Result = ValidateTelemetryEvent(Name, Properties);\n\n\tif (!Result.Ok) throw new Error(`telemetry schema refused ${Name}: ${Result.Refusal}`);\n\n\treturn Result.Event;\n}\n\n");

	Out.push_str("export function TelemetrySessionStartName(Tier: string): string {\n\treturn `land:${Tier}:session:start`;\n}\n\n");

	Out.push_str("export function TelemetryErrorName(Tier: string): string {\n\treturn `land:${Tier}:error`;\n}\n\n");

	Out.push_str("export function TelemetryIPCSpanName(Command: string, Error: boolean): string {\n\treturn Error ? `land:mountain:ipc:${Command}:error` : `land:mountain:ipc:${Command}`;\n}\n\n");

	Out
}

use std::fmt::Write as _;
