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
//! - `Validate_Event(Id, Properties)` refuses unknown events, unknown
//!   properties, missing required properties and values that do not match the
//!   declared type (mechanism: `Refusal`).
//! - `Render_Rust()` and `Render_TypeScript()` are pure functions of this
//!   table; Common's build script validates the schema, writes both checked-in
//!   projections and reruns when this file changes.
//! - `Digest()` is the FNV-1a 64-bit provenance stamp carried in both generated
//!   projections.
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

	pub Id:&'static str,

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
	Id:&'static str,

	Variant:&'static str,

	Severity:Severity,

	Privacy:Privacy,

	Properties:&'static [Property],
) -> Event {

	Event {
		Id,

		Variant,

		Kind:EventKind::Span,

		Severity,

		Privacy,

		OTelName:Id,

		OneDSName:Id,

		ErrorSuffix:false,

		Properties,
	}
}

const fn Point(
	Id:&'static str,

	Variant:&'static str,

	Severity:Severity,

	Privacy:Privacy,

	Properties:&'static [Property],
) -> Event {

	Event {
		Id,

		Variant,

		Kind:EventKind::Event,

		Severity,

		Privacy,

		OTelName:Id,

		OneDSName:Id,

		ErrorSuffix:false,

		Properties,
	}
}

/// Detail property table for the one browser mark that carries
/// `detail.available`.
pub const MARK_PROBE_PROPERTIES:&[Property] =
	&[Flag("available", false, Privacy::Operational, "available")];

/// Optional detail property table for a browser mark id.
pub fn MarkProperties(Id:&str) -> &'static [Property] {

	if Id == "land:browserproxy:proxy:probe" {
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

		Id:"land:mountain:ipc:{command}",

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

	Span(
		"lifecycle:config:initialize",

		"LifecycleConfigInitialize",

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
		"lifecycle:config:remerge-after-extension-scan",

		"LifecycleConfigRemergeAfterExtensionScan",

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
	Span(
		"mountain:exthost:request",

		"MountainExtHostRequest",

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
pub fn MarkVariant(Id:&str) -> String {

	let mut Variant = String::from("Mark");

	for Segment in Id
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

	let Canonical = match Lower.as_str() {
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
	};

	Canonical.to_string()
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

	let mut Ids:Vec<&'static str> = Vec::new();

	let mut Variants:Vec<String> = Vec::new();

	for Each in EVENTS {
		if Each.Id.is_empty()

			|| Each.Variant.is_empty()

			|| Each.OTelName.is_empty()

			|| Each.OneDSName.is_empty()

		{
			return Err(
				"telemetry schema row has an empty id, variant or mapping name",
			);
		}

		if Ids.contains(&Each.Id) {
			return Err("telemetry schema has a duplicate event id");
		}

		Ids.push(Each.Id);

		if Variants.contains(&Each.Variant.to_string()) {
			return Err("telemetry schema has a duplicate event variant");
		}

		Variants.push(Each.Variant.to_string());

		if Each.Kind == EventKind::Mark {
			return Err(
				"telemetry schema events must not use the synthetic mark kind",
			);
		}

		if Each.ErrorSuffix && !Each.Id.contains("{command}") {
			return Err(
				"only the command-templated event may carry an error suffix",
			);
		}

		if Each.Id.contains('{')

			&& !Each.Id.contains("{tier}")

			&& !Each.Id.contains("{command}")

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

	for Id in MARKS {
		if !Id.starts_with("land:") {
			return Err("telemetry schema browser mark must start with land:");
		}

		if Ids.contains(Id) {
			return Err("telemetry schema has a duplicate event or mark id");
		}

		Ids.push(Id);

		let Variant = MarkVariant(Id);

		if Variants.contains(&Variant) {
			return Err("telemetry schema has a duplicate mark variant");
		}

		Variants.push(Variant);
	}

	Ok(())
}

/// Resolve one exact or templated event id to its authored row.
pub fn Resolve(Id:&str) -> Option<&'static Event> {

	for Each in EVENTS {
		if !Each.Id.contains('{') && Each.Id == Id {
			return Some(Each);
		}
	}

	if Id.ends_with(":error") && Id.starts_with("land:mountain:ipc:") {
		let Command = Id
			.trim_start_matches("land:mountain:ipc:")
			.trim_end_matches(":error");

		if IsCommand(Command) {
			return EVENTS.iter().find(|Each| Each.Variant == "MountainIPC");
		}
	}

	for Each in EVENTS {
		if Each.Id == "land:{tier}:session:start"
			|| Each.Id == "land:{tier}:error"
		{
			let Prefix = "land:";

			let Suffix = if Each.Id.ends_with("session:start") {
				":session:start"
			} else {
				":error"
			};

			if let Some(Tier) = Id
				.strip_prefix(Prefix)
				.and_then(|Rest| Rest.strip_suffix(Suffix))

			{
				if TIERS.contains(&Tier) {
					return Some(Each);
				}
			}
		}

		if Each.Variant == "MountainIPC" {
			let Prefix = "land:mountain:ipc:";

			if let Some(Command) = Id.strip_prefix(Prefix) {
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
pub fn ResolveMark(Id:&str) -> Option<&'static str> {

	MARKS.iter().find(|Each| **Each == Id).copied()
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
	Id:&str,

	Properties:&[(&str, &str)],
) -> Result<(), Refusal> {

	if let Some(Row) = Resolve(Id) {
		return Validate_Properties(Row.Properties, Properties);
	}

	if let Some(Mark) = ResolveMark(Id) {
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
pub fn IpcSpanName(Command:&str, Error:bool) -> String {

	match Error {
		true => format!("land:mountain:ipc:{}:error", Command),

		false => format!("land:mountain:ipc:{}", Command),
	}
}

/// FNV-1a 64-bit provenance digest over the canonical row text.
pub fn Digest() -> String {

	let mut Hash:u64 = 0xCBF29CE484222325;

	for Each in EVENTS {
		Feed(&mut Hash, Each.Id);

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

	for Id in MARKS {
		Feed(&mut Hash, Id);

		for Prop in MarkProperties(Id) {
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

fn MarkRow(Id:&'static str) -> Event {

	Event {
		Id,

		Variant:"",

		Kind:EventKind::Mark,

		Severity:Severity::Info,

		Privacy:Privacy::Public,

		OTelName:Id,

		OneDSName:Id,

		ErrorSuffix:false,

		Properties:&[],
	}
}

/// Render the checked-in Rust projection from the authored rows.
pub fn Render_Rust() -> String {

	let mut Out = String::new();

	Out.push_str("// @generated by Common::Telemetry::Schema from Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs; do not edit.\n");

	Out.push_str(&format!(
		"// Schema version {} digest {}.\n",

		VERSION,

		Digest()
	));

	Out.push_str("//! # Common::Generated::TelemetrySchema: generated typed telemetry events, constants and OTel/1DS mapping tables\n//!\n//! ## Contract\n//!\n//! - `Event` is the closed enum generated from `Telemetry::Schema::EVENTS` and `MARKS`.\n//! - `Id`, `OTelName`, `OneDSName`, `Severity`, `Privacy`, `Kind` and `Properties` project each authored row.\n//! - `From_Str` and `Resolve` map wire ids back to the closed enum; `Validate_Properties` rejects unknown properties, missing required properties and mistyped values.\n//! - `Keys`, `OTelAttributes` and `OneDSKeys` are the generated constants consumers pass instead of hand strings.\n//!\n//! ## Limits\n//!\n//! - Generated: edit the schema in `Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs` and rebuild Common.\n\n");

	Out.push_str(&format!("/// Schema version authored in `Telemetry::Schema`.\npub const SCHEMA_VERSION:&str = \"{}\";\n\n", VERSION));

	Out.push_str(&format!("/// FNV-1a 64-bit digest of the authored schema rows.\npub const SCHEMA_DIGEST:&str = \"{}\";\n\n", Digest()));

	Out.push_str("/// Owner of the authored rows.\npub const SCHEMA_OWNER:&str = \"Common::Telemetry::Schema\";\n\n");

	// Closed Event enum.
	Out.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum Event {\n");

	for Each in EVENTS {
		Out.push_str(&format!("\t{},\n\n", Each.Variant));
	}

	for Id in MARKS {
		Out.push_str(&format!("\t{},\n\n", MarkVariant(Id)));
	}

	Out.push_str("}\n\n");

	Out.push_str("impl Event {\n\t/// Every generated event in authored order.\n\tpub const ALL:&'static [Event] = &[\n");

	for Each in EVENTS {
		Out.push_str(&format!("\t\tEvent::{},\n", Each.Variant));
	}

	for Id in MARKS {
		Out.push_str(&format!("\t\tEvent::{},\n", MarkVariant(Id)));
	}

	Out.push_str("\t];\n\n");

	// Id
	Out.push_str("\t/// Stable wire event id (templates keep their `{tier}` or `{command}` placeholder).\n\tpub fn Id(self) -> &'static str {\n\t\tmatch self {\n");

	for Each in EVENTS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => \"{}\",\n",

			Each.Variant,

			EscapeRust(Each.Id)
		));
	}

	for Id in MARKS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => \"{}\",\n",

			MarkVariant(Id),

			EscapeRust(Id)
		));
	}

	Out.push_str("\t\t}\n\t}\n\n");

	// Variant
	Out.push_str("\t/// Generated Rust/TS variant name.\n\tpub fn Variant(self) -> &'static str {\n\t\tmatch self {\n");

	for Each in EVENTS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => \"{}\",\n",

			Each.Variant, Each.Variant
		));
	}

	for Id in MARKS {
		let V = MarkVariant(Id);

		Out.push_str(&format!("\t\t\tEvent::{} => \"{}\",\n", V, V));
	}

	Out.push_str("\t\t}\n\t}\n\n");

	// Kind
	Out.push_str("\t/// Emitted record kind.\n\tpub fn Kind(self) -> crate::Telemetry::Schema::EventKind {\n\t\tmatch self {\n");

	for Each in EVENTS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => crate::Telemetry::Schema::EventKind::{},\n",

			Each.Variant,

			match Each.Kind {
				EventKind::Span => "Span",
				EventKind::Event => "Event",
				EventKind::Mark => "Mark",
			}
		));
	}

	for Id in MARKS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => crate::Telemetry::Schema::EventKind::Mark,\n",

			MarkVariant(Id)
		));
	}

	Out.push_str("\t\t}\n\t}\n\n");

	// Severity
	Out.push_str("\t/// Authored severity class.\n\tpub fn Severity(self) -> crate::Telemetry::Schema::Severity {\n\t\tmatch self {\n");

	for Each in EVENTS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => crate::Telemetry::Schema::Severity::{},\n",

			Each.Variant,

			match Each.Severity {
				Severity::Debug => "Debug",
				Severity::Info => "Info",
				Severity::Warn => "Warn",
				Severity::Error => "Error",
			}
		));
	}

	for Id in MARKS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => crate::Telemetry::Schema::Severity::Info,\n",

			MarkVariant(Id)
		));
	}

	Out.push_str("\t\t}\n\t}\n\n");

	// Privacy
	Out.push_str("\t/// Authored privacy class.\n\tpub fn Privacy(self) -> crate::Telemetry::Schema::Privacy {\n\t\tmatch self {\n");

	for Each in EVENTS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => crate::Telemetry::Schema::Privacy::{},\n",

			Each.Variant,

			match Each.Privacy {
				Privacy::Public => "Public",
				Privacy::Operational => "Operational",
				Privacy::Identifier => "Identifier",
				Privacy::Sensitive => "Sensitive",
			}
		));
	}

	for Id in MARKS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => crate::Telemetry::Schema::Privacy::Public,\n",

			MarkVariant(Id)
		));
	}

	Out.push_str("\t\t}\n\t}\n\n");

	// OTelName
	Out.push_str("\t/// OTel span name projected from the row.\n\tpub fn OTelName(self) -> &'static str {\n\t\tmatch self {\n");

	for Each in EVENTS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => \"{}\",\n",

			Each.Variant,

			EscapeRust(Each.OTelName)
		));
	}

	for Id in MARKS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => \"{}\",\n",

			MarkVariant(Id),

			EscapeRust(Id)
		));
	}

	Out.push_str("\t\t}\n\t}\n\n");

	// OneDSName
	Out.push_str("\t/// 1DS event name projected from the row.\n\tpub fn OneDSName(self) -> &'static str {\n\t\tmatch self {\n");

	for Each in EVENTS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => \"{}\",\n",

			Each.Variant,

			EscapeRust(Each.OneDSName)
		));
	}

	for Id in MARKS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => \"{}\",\n",

			MarkVariant(Id),

			EscapeRust(Id)
		));
	}

	Out.push_str("\t\t}\n\t}\n\n");

	// Properties
	Out.push_str("\t/// Declared typed properties for the row.\n\tpub fn Properties(self) -> &'static [crate::Telemetry::Schema::Property] {\n\t\tmatch self {\n");

	for Each in EVENTS {
		Out.push_str(&format!(
			"\t\t\tEvent::{} => crate::Generated::TelemetrySchema::PROPERTIES_{},\n",

			Each.Variant, Each.Variant
		));
	}

	for Id in MARKS {
		let V = MarkVariant(Id);

		if *Id == "land:browserproxy:proxy:probe" {
			Out.push_str(&format!(
				"\t\t\tEvent::{} => crate::Telemetry::Schema::MARK_PROBE_PROPERTIES,\n",

				V
			));
		} else {
			Out.push_str(&format!("\t\t\tEvent::{} => &[],\n", V));
		}
	}

	Out.push_str("\t\t}\n\t}\n\n");

	// From_Str
	Out.push_str("\t/// Resolve one exact static wire id; templated ids use `Resolve`.\n\tpub fn From_Str(Id:&str) -> Option<Event> {\n\t\tmatch Id {\n");

	for Each in EVENTS {
		if !Each.Id.contains('{') {
			Out.push_str(&format!(
				"\t\t\t\"{}\" => Some(Event::{}),\n",

				EscapeRust(Each.Id),

				Each.Variant
			));
		}
	}

	for Id in MARKS {
		Out.push_str(&format!(
			"\t\t\t\"{}\" => Some(Event::{}),\n",

			EscapeRust(Id),

			MarkVariant(Id)
		));
	}

	Out.push_str("\t\t\t_ => None,\n\t\t}\n\t}\n\n");

	// Resolve
	Out.push_str("\t/// Resolve a static or templated wire id to its authored row.\n\tpub fn Resolve(Id:&str) -> Option<Event> {\n\t\tif let Some(Found) = Self::From_Str(Id) {\n\t\t\treturn Some(Found);\n\t\t}\n\n\t\tlet Row = crate::Telemetry::Schema::Resolve(Id)?;\n\n\t\tmatch Row.Variant {\n\t\t\t\"SessionStart\" => Some(Event::SessionStart),\n\t\t\t\"Error\" => Some(Event::Error),\n\t\t\t\"MountainIPC\" => Some(Event::MountainIPC),\n\t\t\t_ => None,\n\t\t}\n\t}\n\n");

	// Validate_Properties
	Out.push_str("\t/// Validate a property set against this row; unknown, missing required and mistyped values are refused.\n\tpub fn Validate_Properties(self, Properties:&[(&str, &str)]) -> Result<(), crate::Telemetry::Schema::Refusal> {\n\t\tcrate::Telemetry::Schema::Validate_Properties(self.Properties(), Properties)\n\t}\n}\n\n");

	// Property tables
	for Each in EVENTS {
		Out.push_str(&format!(
			"const PROPERTIES_{}:&[crate::Telemetry::Schema::Property] = &[\n",

			Each.Variant
		));

		for Prop in Each.Properties {
			let Ty = match Prop.Type {
				PropertyType::String => "String",

				PropertyType::Integer => "Integer",

				PropertyType::Boolean => "Boolean",
			};

			let Pv = match Prop.Privacy {
				Privacy::Public => "Public",

				Privacy::Operational => "Operational",

				Privacy::Identifier => "Identifier",

				Privacy::Sensitive => "Sensitive",
			};

			Out.push_str(&format!("\tcrate::Telemetry::Schema::Property {{ Key:\"{}\", Type:crate::Telemetry::Schema::PropertyType::{}, Required:{}, Privacy:crate::Telemetry::Schema::Privacy::{}, OTelAttribute:\"{}\", OneDSKey:\"{}\" }},\n", EscapeRust(Prop.Key), Ty, Prop.Required, Pv, EscapeRust(Prop.OTelAttribute), EscapeRust(Prop.OneDSKey)));
		}

		Out.push_str("];\n\n");
	}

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

	for Id in MARKS {
		for Prop in MarkProperties(Id) {
			if !SeenKeys.contains(&Prop.Key) {
				SeenKeys.push(Prop.Key);

				KeyConsts.push((KeyVariant(Prop.Key), Prop.Key));
			}
		}
	}

	KeyConsts.sort_by(|A, B| A.0.cmp(&B.0));

	Out.push_str("/// Generated property-key constants; pass these instead of hand strings.\npub mod Keys {\n");

	for (Const, Key) in &KeyConsts {
		Out.push_str(&format!(
			"\tpub const {}:&str = \"{}\";\n",

			Const,

			EscapeRust(Key)
		));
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

	for Id in MARKS {
		for Prop in MarkProperties(Id) {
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
		Out.push_str(&format!(
			"\tpub const {}:&str = \"{}\";\n",

			Const,

			EscapeRust(Attr)
		));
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

	for Id in MARKS {
		for Prop in MarkProperties(Id) {
			if !SeenOneDS.contains(&Prop.OneDSKey) {
				SeenOneDS.push(Prop.OneDSKey);

				OneDSConsts.push((KeyVariant(Prop.OneDSKey), Prop.OneDSKey));
			}
		}
	}

	OneDSConsts.sort_by(|A, B| A.0.cmp(&B.0));

	Out.push_str("/// Generated 1DS property-key constants; pass these instead of hand strings.\npub mod OneDSKeys {\n");

	for (Const, Key) in &OneDSConsts {
		Out.push_str(&format!(
			"\tpub const {}:&str = \"{}\";\n",

			Const,

			EscapeRust(Key)
		));
	}

	Out.push_str("}\n\n");

	// Mapping table.
	Out.push_str("/// One row of the generated OTel / 1DS mapping table.\n#[derive(Clone, Copy, Debug)]\npub struct Mapping {\n\tpub Event:Event,\n\tpub Kind:&'static str,\n\tpub Severity:&'static str,\n\tpub Privacy:&'static str,\n\tpub OTelName:&'static str,\n\tpub OneDSName:&'static str,\n\tpub OTelAttributes:&'static [(&'static str, &'static str)],\n\tpub OneDSKeys:&'static [(&'static str, &'static str)],\n}\n\n");

	Out.push_str("/// Closed OTel and 1DS mapping table for every generated event.\npub const MAPPINGS:&[Mapping] = &[\n");

	for Each in EVENTS {
		Out.push_str(&format!("\tMapping {{ Event:Event::{}, Kind:\"{}\", Severity:\"{}\", Privacy:\"{}\", OTelName:\"{}\", OneDSName:\"{}\", OTelAttributes:&[", Each.Variant, Each.Kind.AsStr(), Each.Severity.AsStr(), Each.Privacy.AsStr(), EscapeRust(Each.OTelName), EscapeRust(Each.OneDSName)));

		for Prop in Each.Properties {
			Out.push_str(&format!(
				"(\"{}\", \"{}\"), ",

				EscapeRust(Prop.Key),

				EscapeRust(Prop.OTelAttribute)
			));
		}

		Out.push_str("], OneDSKeys:&[");

		for Prop in Each.Properties {
			Out.push_str(&format!(
				"(\"{}\", \"{}\"), ",

				EscapeRust(Prop.Key),

				EscapeRust(Prop.OneDSKey)
			));
		}

		Out.push_str("] },\n");
	}

	for Id in MARKS {
		let Attrs = if *Id == "land:browserproxy:proxy:probe" {
			"OTelAttributes:&[(\"available\", \"available\")], OneDSKeys:&[(\"available\", \"available\")]"
		} else {
			"OTelAttributes:&[], OneDSKeys:&[]"
		};

		Out.push_str(&format!("\tMapping {{ Event:Event::{}, Kind:\"mark\", Severity:\"info\", Privacy:\"public\", OTelName:\"{}\", OneDSName:\"{}\", {} }},\n", MarkVariant(Id), EscapeRust(Id), EscapeRust(Id), Attrs));
	}

	Out.push_str("];\n\n");

	// Dynamic name helpers.
	Out.push_str("/// OTel span name for a session-start event of one tier.\npub fn SessionStartName(Tier:&str) -> String {\n\tcrate::Telemetry::Schema::SessionStartName(Tier)\n}\n\n");

	Out.push_str("/// OTel span name for an error event of one tier.\npub fn ErrorName(Tier:&str) -> String {\n\tcrate::Telemetry::Schema::ErrorName(Tier)\n}\n\n");

	Out.push_str("/// OTel span name for one Mountain IPC invocation outcome.\npub fn IpcSpanName(Command:&str, Error:bool) -> String {\n\tcrate::Telemetry::Schema::IpcSpanName(Command, Error)\n}\n\n");

	Out.push_str("/// Validate one wire event id and its properties against the schema.\npub fn Validate_Event(Id:&str, Properties:&[(&str, &str)]) -> Result<(), crate::Telemetry::Schema::Refusal> {\n\tcrate::Telemetry::Schema::Validate_Event(Id, Properties)\n}\n\n");

	Out
}

/// Render the checked-in TypeScript projection from the authored rows.
pub fn Render_TypeScript() -> String {

	let mut Out = String::new();

	Out.push_str("// @generated by Common::Telemetry::Schema from Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs; do not edit.\n");

	Out.push_str(&format!(
		"// Schema version {} digest {}.\n",

		VERSION,

		Digest()
	));

	Out.push_str("/**\n * # Common/TypeScript/Generated/TelemetrySchema.ts: generated typed telemetry event constructors, constants and OTel/1DS mapping tables.\n *\n * @module Common/TypeScript/Generated/TelemetrySchema\n *\n * ## Contract\n *\n * - `TelemetryEvents` maps generated variant names to wire event ids; `TelemetryAttributes` and `TelemetryOneDSKeys` are the generated property constants.\n * - `TelemetryEventTable` and `TelemetryMappings` project every authored row.\n * - `ResolveTelemetryEvent`, `ValidateTelemetryEvent` and `CreateTelemetryEvent` accept only schema events and declared properties; unknown events, unknown properties, missing required properties and mistyped values are refused.\n * - `TelemetrySessionStartName`, `TelemetryErrorName` and `TelemetryIPCSpanName` build the templated OTel names.\n *\n * ## Limits\n *\n * - Generated: edit the schema in `Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs` and rebuild Common.\n */\n\n");

	Out.push_str(&format!(
		"export const TelemetrySchemaVersion = \"{}\" as const;\n\n",

		VERSION
	));

	Out.push_str(&format!(
		"export const TelemetrySchemaDigest = \"{}\" as const;\n\n",

		Digest()
	));

	// Events constants object.
	Out.push_str("export const TelemetryEvents = {\n");

	for Each in EVENTS {
		Out.push_str(&format!(
			"\t{}: \"{}\",\n",

			Each.Variant,

			EscapeTypeScript(Each.Id)
		));
	}

	for Id in MARKS {
		Out.push_str(&format!(
			"\t{}: \"{}\",\n",

			MarkVariant(Id),

			EscapeTypeScript(Id)
		));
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

	for Id in MARKS {
		for Prop in MarkProperties(Id) {
			if !SeenKeys.contains(&Prop.Key) {
				SeenKeys.push(Prop.Key);

				KeyConsts.push((KeyVariant(Prop.Key), Prop.Key));
			}
		}
	}

	KeyConsts.sort_by(|A, B| A.0.cmp(&B.0));

	Out.push_str("export const TelemetryAttributes = {\n");

	for (Const, Key) in &KeyConsts {
		Out.push_str(&format!("\t{}: \"{}\",\n", Const, EscapeTypeScript(Key)));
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

	for Id in MARKS {
		for Prop in MarkProperties(Id) {
			if !SeenOneDS.contains(&Prop.OneDSKey) {
				SeenOneDS.push(Prop.OneDSKey);

				OneDSConsts.push((KeyVariant(Prop.OneDSKey), Prop.OneDSKey));
			}
		}
	}

	OneDSConsts.sort_by(|A, B| A.0.cmp(&B.0));

	Out.push_str("export const TelemetryOneDSKeys = {\n");

	for (Const, Key) in &OneDSConsts {
		Out.push_str(&format!("\t{}: \"{}\",\n", Const, EscapeTypeScript(Key)));
	}

	Out.push_str("} as const;\n\n");

	// Types.
	Out.push_str("export interface TelemetryPropertyDefinition {\n\treadonly Key: string;\n\treadonly Type: \"string\" | \"integer\" | \"boolean\";\n\treadonly Required: boolean;\n\treadonly Privacy: \"public\" | \"operational\" | \"identifier\" | \"sensitive\";\n\treadonly OTelAttribute: string;\n\treadonly OneDSKey: string;\n}\n\n");

	Out.push_str("export interface TelemetryEventDefinition {\n\treadonly Id: string;\n\treadonly Variant: string;\n\treadonly Kind: \"span\" | \"event\" | \"mark\";\n\treadonly Severity: \"debug\" | \"info\" | \"warn\" | \"error\";\n\treadonly Privacy: \"public\" | \"operational\" | \"identifier\" | \"sensitive\";\n\treadonly OTelName: string;\n\treadonly OneDSName: string;\n\treadonly Properties: readonly TelemetryPropertyDefinition[];\n}\n\n");

	Out.push_str("export interface TelemetryMapping {\n\treadonly Event: string;\n\treadonly Kind: string;\n\treadonly Severity: string;\n\treadonly Privacy: string;\n\treadonly OTelName: string;\n\treadonly OneDSName: string;\n\treadonly OTelAttributes: readonly (readonly [string, string])[];\n\treadonly OneDSKeys: readonly (readonly [string, string])[];\n}\n\n");

	Out.push_str("export type TelemetryValidation = { readonly Ok: true; readonly Event: TelemetryEventDefinition } | { readonly Ok: false; readonly Refusal: \"unknown-event\" | \"unknown-property\" | \"missing-property\" | \"invalid-property-value\" };\n\n");

	// Table.
	Out.push_str(
		"export const TelemetryEventTable: readonly TelemetryEventDefinition[] = [\n",
	);

	for Each in EVENTS {
		Out.push_str(&format!("\t{{ Id: \"{}\", Variant: \"{}\", Kind: \"{}\", Severity: \"{}\", Privacy: \"{}\", OTelName: \"{}\", OneDSName: \"{}\", Properties: [", EscapeTypeScript(Each.Id), Each.Variant, Each.Kind.AsStr(), Each.Severity.AsStr(), Each.Privacy.AsStr(), EscapeTypeScript(Each.OTelName), EscapeTypeScript(Each.OneDSName)));

		for Prop in Each.Properties {
			Out.push_str(&format!("{{ Key: \"{}\", Type: \"{}\", Required: {}, Privacy: \"{}\", OTelAttribute: \"{}\", OneDSKey: \"{}\" }}, ", EscapeTypeScript(Prop.Key), Prop.Type.AsStr(), Prop.Required, Prop.Privacy.AsStr(), EscapeTypeScript(Prop.OTelAttribute), EscapeTypeScript(Prop.OneDSKey)));
		}

		Out.push_str("] },\n");
	}

	for Id in MARKS {
		let V = MarkVariant(Id);

		let Props = if *Id == "land:browserproxy:proxy:probe" {
			"Properties: [{ Key: \"available\", Type: \"boolean\", Required: false, Privacy: \"operational\", OTelAttribute: \"available\", OneDSKey: \"available\" }] "
		} else {
			"Properties: [] "
		};

		Out.push_str(&format!("\t{{ Id: \"{}\", Variant: \"{}\", Kind: \"mark\", Severity: \"info\", Privacy: \"public\", OTelName: \"{}\", OneDSName: \"{}\", {} }},\n", EscapeTypeScript(Id), V, EscapeTypeScript(Id), EscapeTypeScript(Id), Props));
	}

	Out.push_str("];\n\n");

	// Mapping table.
	Out.push_str(
		"export const TelemetryMappings: readonly TelemetryMapping[] = [\n",
	);

	for Each in EVENTS {
		Out.push_str(&format!("\t{{ Event: \"{}\", Kind: \"{}\", Severity: \"{}\", Privacy: \"{}\", OTelName: \"{}\", OneDSName: \"{}\", OTelAttributes: [", Each.Variant, Each.Kind.AsStr(), Each.Severity.AsStr(), Each.Privacy.AsStr(), EscapeTypeScript(Each.OTelName), EscapeTypeScript(Each.OneDSName)));

		for Prop in Each.Properties {
			Out.push_str(&format!(
				"[\"{}\", \"{}\"], ",

				EscapeTypeScript(Prop.Key),

				EscapeTypeScript(Prop.OTelAttribute)
			));
		}

		Out.push_str("], OneDSKeys: [");

		for Prop in Each.Properties {
			Out.push_str(&format!(
				"[\"{}\", \"{}\"], ",

				EscapeTypeScript(Prop.Key),

				EscapeTypeScript(Prop.OneDSKey)
			));
		}

		Out.push_str("] },\n");
	}

	for Id in MARKS {
		let Attrs = if *Id == "land:browserproxy:proxy:probe" {
			"OTelAttributes: [[\"available\", \"available\"]], OneDSKeys: [[\"available\", \"available\"]]"
		} else {
			"OTelAttributes: [], OneDSKeys: []"
		};

		Out.push_str(&format!("\t{{ Event: \"{}\", Kind: \"mark\", Severity: \"info\", Privacy: \"public\", OTelName: \"{}\", OneDSName: \"{}\", {} }},\n", MarkVariant(Id), EscapeTypeScript(Id), EscapeTypeScript(Id), Attrs));
	}

	Out.push_str("];\n\n");

	// Functions.
	Out.push_str("const Tiers = [\"mountain\", \"air\", \"echo\", \"rest\", \"grove\", \"mist\", \"sidecar\", \"common\"] as const;\n\n");

	Out.push_str("const IsCommand = (Command: string): boolean => Command.length > 0 && /^[A-Za-z0-9_.:-]+$/.test(Command);\n\n");

	Out.push_str("export function ResolveTelemetryEvent(Name: string): TelemetryEventDefinition | undefined {\n\tconst Exact = TelemetryEventTable.find((Each) => !Each.Id.includes(\"{\") && Each.Id === Name);\n\n\tif (Exact) return Exact;\n\n\tif (Name.startsWith(\"land:mountain:ipc:\")) {\n\t\tconst Tail = Name.slice(\"land:mountain:ipc:\".length);\n\n\t\tconst Command = Tail.endsWith(\":error\") ? Tail.slice(0, -\":error\".length) : Tail;\n\n\t\tif (IsCommand(Command)) return TelemetryEventTable.find((Each) => Each.Variant === \"MountainIPC\");\n\t}\n\n\tfor (const Suffix of [\":session:start\", \":error\"]) {\n\t\tif (Name.startsWith(\"land:\") && Name.endsWith(Suffix)) {\n\t\t\tconst Tier = Name.slice(\"land:\".length, -Suffix.length);\n\n\t\t\tif ((Tiers as readonly string[]).includes(Tier)) {\n\t\t\t\treturn TelemetryEventTable.find((Each) => Each.Id === `land:{tier}${Suffix}`);\n\t\t\t}\n\t\t}\n\t}\n\n\treturn undefined;\n}\n\n");

	Out.push_str("export function ValidateTelemetryEvent(Name: string, Properties: Record<string, string> = {}): TelemetryValidation {\n\tconst Event = ResolveTelemetryEvent(Name);\n\n\tif (!Event) return { Ok: false, Refusal: \"unknown-event\" };\n\n\tfor (const [Key, Value] of Object.entries(Properties)) {\n\t\tconst Prop = Event.Properties.find((Each) => Each.Key === Key);\n\n\t\tif (!Prop) return { Ok: false, Refusal: \"unknown-property\" };\n\n\t\tif (Prop.Type === \"integer\" && !/^-?[0-9]+$/.test(Value)) return { Ok: false, Refusal: \"invalid-property-value\" };\n\n\t\tif (Prop.Type === \"boolean\" && Value !== \"true\" && Value !== \"false\") return { Ok: false, Refusal: \"invalid-property-value\" };\n\t}\n\n\tfor (const Prop of Event.Properties) {\n\t\tif (Prop.Required && !(Prop.Key in Properties)) return { Ok: false, Refusal: \"missing-property\" };\n\t}\n\n\treturn { Ok: true, Event };\n}\n\n");

	Out.push_str("export function CreateTelemetryEvent(Name: TelemetryEventName | string, Properties: Record<string, string> = {}): TelemetryEventDefinition {\n\tconst Result = ValidateTelemetryEvent(Name, Properties);\n\n\tif (!Result.Ok) throw new Error(`telemetry schema refused ${Name}: ${Result.Refusal}`);\n\n\treturn Result.Event;\n}\n\n");

	Out.push_str("export function TelemetrySessionStartName(Tier: string): string {\n\treturn `land:${Tier}:session:start`;\n}\n\n");

	Out.push_str("export function TelemetryErrorName(Tier: string): string {\n\treturn `land:${Tier}:error`;\n}\n\n");

	Out.push_str("export function TelemetryIPCSpanName(Command: string, Error: boolean): string {\n\treturn Error ? `land:mountain:ipc:${Command}:error` : `land:mountain:ipc:${Command}`;\n}\n\n");

	Out
}
