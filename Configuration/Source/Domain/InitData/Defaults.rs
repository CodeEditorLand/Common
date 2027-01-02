//! # InitData::Defaults: explicit extension-host InitData defaults with reasons
//! 
//! ## Contract
//!
//! - `Rows`: the 12 explicit `InitData` defaults (dotted field path, typed
//!   value and reason) shared by Mountain's extension-host payload builder and
//!   Cocoon's `Protocol/InitData` builder through the generated
//!   `InitDataDefaults.ts` projection.
//! - The typed constants (`Auto_Start`, `Ui_Kind`, `Workspace`, ...) are the
//!   same values used by `Rows`; a consumer reads the constant instead of
//!   repeating a literal.
//! - `Find(Field)` resolves one row by its dotted field path.
//!
//! ## Limits
//!
//! - Value rows only; product resolution, environment overrides and payload
//!   assembly stay with Mountain and Cocoon.

/// One explicit `InitData` default: field path, typed value and reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
	/// Dotted `InitData` field path.
	pub Field: &'static str,

	/// Typed default value.
	pub Value: Value,

	/// Why this default is chosen.
	pub Reason: &'static str,
}

/// Typed default value of one `InitData` field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
	/// Boolean default.
	Bool(bool),

	/// Integer default.
	Integer(i64),

	/// Null default.
	Null,

	/// String default.
	String(&'static str),
}

impl Value {
	/// Projects this default to its JSON wire value.
	pub fn Json(self) -> serde_json::Value {
		match self {
			Self::Bool(Inner) => serde_json::Value::Bool(Inner),

			Self::Integer(Inner) => serde_json::Value::from(Inner),

			Self::Null => serde_json::Value::Null,

			Self::String(Inner) => serde_json::Value::String(Inner.to_string()),
		}
	}
}

/// `autoStart` default: Cocoon drives activation explicitly via `Drive`.
pub const Auto_Start: bool = false;

/// `uiKind` default: desktop extension host kind (`UIKind.Desktop`).
pub const Ui_Kind: i32 = 1;

/// `workspace` default: no workspace until a workspace Tile exists.
pub const Workspace: Value = Value::Null;

/// `remote.isRemote` default: local extension host, no remote authority.
pub const Remote_Is_Remote: bool = false;

/// `logLevel` default: default ext-host log level (`LogLevel.Info`).
pub const Log_Level: i32 = 3;

/// `version` default: product version fallback when product.json is absent.
pub const Version: &str = "1.118.0";

/// `commit` default: product commit fallback when product.json is absent.
pub const Commit: &str = "dev";

/// `quality` default: product quality fallback when product.json is absent.
pub const Quality: &str = "stable";

/// `environment.appName` default: product name fallback when product.json is absent.
pub const App_Name: &str = "Land";

/// `telemetryInfo.devDeviceId` default: fixed dev seed; telemetry is opt-in OTLP only.
pub const Dev_Device_Id: &str = "land-dev-device";

/// `telemetryInfo.machineId` default: fixed dev seed; telemetry is opt-in OTLP only.
pub const Machine_Id: &str = "land-machine";

/// `telemetryInfo.sqmId` default: fixed dev seed; telemetry is opt-in OTLP only.
pub const Sqm_Id: &str = "land-sqm";

/// Every explicit `InitData` default in projection order (12 rows).
pub const Rows: [Row; 12] = [
	Row {
		Field: "autoStart",

		Value: Value::Bool(Auto_Start),

		Reason: "Cocoon drives activation explicitly via Drive",
	},

	Row {
		Field: "uiKind",

		Value: Value::Integer(Ui_Kind as i64),

		Reason: "desktop extension host kind",
	},

	Row {
		Field: "workspace",

		Value: Workspace,

		Reason: "empty workspace until a workspace Tile exists",
	},

	Row {
		Field: "remote.isRemote",

		Value: Value::Bool(Remote_Is_Remote),

		Reason: "local extension host, no remote authority",
	},

	Row {
		Field: "logLevel",

		Value: Value::Integer(Log_Level as i64),

		Reason: "default ext-host log level",
	},

	Row {
		Field: "version",

		Value: Value::String(Version),

		Reason: "product version fallback when product.json is absent",
	},

	Row {
		Field: "commit",

		Value: Value::String(Commit),

		Reason: "product commit fallback when product.json is absent",
	},

	Row {
		Field: "quality",

		Value: Value::String(Quality),

		Reason: "product quality fallback when product.json is absent",
	},

	Row {
		Field: "environment.appName",

		Value: Value::String(App_Name),

		Reason: "product name fallback when product.json is absent",
	},

	Row {
		Field: "telemetryInfo.devDeviceId",

		Value: Value::String(Dev_Device_Id),

		Reason: "fixed dev seed; telemetry is opt-in OTLP only",
	},

	Row {
		Field: "telemetryInfo.machineId",

		Value: Value::String(Machine_Id),

		Reason: "fixed dev seed; telemetry is opt-in OTLP only",
	},

	Row {
		Field: "telemetryInfo.sqmId",

		Value: Value::String(Sqm_Id),

		Reason: "fixed dev seed; telemetry is opt-in OTLP only",
	},
];

/// Finds the explicit default for one dotted field path.
pub fn Find(Field: &str) -> Option<&'static Row> {
	Rows.iter().find(|Each| Each.Field == Field)
}
