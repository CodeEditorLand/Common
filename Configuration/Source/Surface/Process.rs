//! # Surface::Process: typed process rows and process-support queries
//!
//! ## Contract
//!
//! - `Row` is the canonical Process body row (`Notice<ProcessKind>` body;
//!   `crate::Notice::Process` = `Notice<ProcessKind>`). It carries the typed
//!   process identity, kind, owner, supported schemas, instances, capabilities,
//!   coverage, support score, status, verification, provenance and weight.
//! - `From_Process_Kind(Name, Kind, Owner)` builds one typed process row from a
//!   VS Code process kind label; `From_Specification` maps one
//!   `Hosted::Process::Specification` onto the same row.
//! - `Coverage_Of`, `Coverage_Gate`, `Processes_For_Schema`, `Supported_Schemas`
//!   derive per-process support coverage and schema-to-process index from rows.
//! - `Edges_Of` projects process rows to canonical `crate::Notice::Link<R>`
//!   relations (`Hosts`, `Supports`, `Runs`, `Owns`); `Pipeline` models a typed
//!   process pipeline whose stages chain input/output schema buffers.
//! - `Process` is not a parallel root: every row is a `Notice<ProcessKind>` body
//!   and every edge is a `Link<R>` container.
//!
//! ## Limits
//!
//! - Pure in-memory rows and checks; process derivation stays in Rest/Maintain.

/// One typed process descriptor row: a VS Code or Land process and the schemas it supports.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Row {
	/// Stable process identity.
	pub ID:String,
	/// Process name.
	pub Name:String,
	/// Process kind (`Main`, `Renderer`, `ExtensionHost`, `Shared`, `Utility`, `Webview`, `External`, `Daemon`).
	pub Kind:String,
	/// Platform/flavor label.
	pub Platform:String,
	/// Build profile label.
	pub Profile:String,
	/// Owning plane (`Rust`, `StockTS`, `Node`, `External`).
	pub Owner:String,
	/// Lifecycle label.
	pub Lifecycle:String,
	/// Schema names this process supports.
	pub Supported_Schemas:Vec<String>,
	/// Instance identities hosted by this process.
	pub Instances:Vec<String>,
	/// Capability labels owned by this process.
	pub Capabilities:Vec<String>,
	/// Coverage label (`Supported`, `Partial`, `Disabled`, `Unsupported`).
	pub Coverage:String,
	/// Support score (0..=100).
	pub Support_Score:u32,
	/// Status label.
	pub Status:String,
	/// Verification label.
	pub Verification:String,
	/// Provenance label (upstream process model version/digest).
	pub Provenance:String,
	/// Portable weight.
	pub Weight:u32,
}

/// Canonical process row alias (`Notice<ProcessKind>` body).
pub type ProcessRow = Row;

impl Row {
	/// Validates process identity, kind, owner and positive weight.
	pub fn Validate(&self) -> Result<(), String> {
		if self.ID.trim().is_empty() || self.Name.trim().is_empty() || self.Kind.trim().is_empty() || self.Owner.trim().is_empty() {
			return Err(format!("process `{}`: id, name, kind and owner must be non-empty", self.ID));
		}
		if self.Weight == 0 {
			return Err(format!("process `{}`: weight must be positive", self.ID));
		}
		Ok(())
	}
}

/// Aggregated per-process support coverage.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Coverage {
	/// Total process rows.
	pub Total:usize,
	/// Supported processes.
	pub Supported:usize,
	/// Unsupported processes.
	pub Unsupported:usize,
	/// Explicitly disabled processes.
	pub Disabled:usize,
	/// Counts by process name.
	pub By_Process:std::collections::BTreeMap<String, usize>,
	/// Counts by owner label.
	pub By_Owner:std::collections::BTreeMap<String, usize>,
	/// Counts by process kind.
	pub By_Kind:std::collections::BTreeMap<String, usize>,
	/// Schema name -> process names supporting it.
	pub Schemas_By_Process:std::collections::BTreeMap<String, Vec<String>>,
	/// Weighted support score (0..=100).
	pub Weighted_Support:f64,
}

/// Computes per-process support coverage and schema-to-process index.
pub fn Coverage_Of(Rows:&[Row]) -> Coverage {
	let mut Out = Coverage::default();
	let mut Weight_Sum:u128 = 0;
	let mut Score_Sum:u128 = 0;
	for Row in Rows {
		Out.Total += 1;
		*Out.By_Process.entry(Row.Name.clone()).or_insert(0) += 1;
		*Out.By_Owner.entry(Row.Owner.clone()).or_insert(0) += 1;
		*Out.By_Kind.entry(Row.Kind.clone()).or_insert(0) += 1;
		let Disabled = Row.Coverage == "Disabled" || Row.Status == "Disabled";
		if Disabled { Out.Disabled += 1; } else if Row.Coverage == "Supported" || Row.Support_Score > 0 { Out.Supported += 1; } else { Out.Unsupported += 1; }
		if !Disabled { Weight_Sum += u128::from(Row.Weight); Score_Sum += u128::from(Row.Weight) * u128::from(Row.Support_Score); }
		for Schema in &Row.Supported_Schemas {
			let Entry = Out.Schemas_By_Process.entry(Schema.clone()).or_default();
			if !Entry.contains(&Row.Name) { Entry.push(Row.Name.clone()); }
		}
	}
	for Names in Out.Schemas_By_Process.values_mut() { Names.sort(); }
	if Weight_Sum > 0 { Out.Weighted_Support = (Score_Sum as f64) / (Weight_Sum as f64); }
	Out
}

/// Process names that support the named schema.
pub fn Processes_For_Schema(Rows:&[Row], Schema_Name:&str) -> Vec<String> {
	let Coverage = Coverage_Of(Rows);
	Coverage.Schemas_By_Process.get(Schema_Name).cloned().unwrap_or_default()
}

/// The schemas a process supports.
pub fn Supported_Schemas(Row:&Row) -> &[String] { Row.Supported_Schemas.as_slice() }

/// Builds one typed process row from a name, kind and owning plane.
pub fn From_Process_Kind(Name:&str, Kind:&str, Owner:&str) -> Row {
	Row {
		ID:format!("process/{Name}"),
		Name:Name.to_string(),
		Kind:Kind.to_string(),
		Platform:String::new(),
		Profile:String::new(),
		Owner:Owner.to_string(),
		Lifecycle:String::from("Declared"),
		Supported_Schemas:Vec::new(),
		Instances:Vec::new(),
		Capabilities:Vec::new(),
		Coverage:String::from("Supported"),
		Support_Score:100,
		Status:String::from("Declared"),
		Verification:String::from("Static"),
		Provenance:String::from("Common::Surface::Process"),
		Weight:1,
	}
}

/// Converts one Hosted process specification into a typed Process row.
pub fn From_Specification(ID:&str, Name:&str, Specification:&Hosted::Process::Specification, Owner:&str) -> Row {
	Row {
		ID:ID.to_string(),
		Name:Name.to_string(),
		Kind:String::from("External"),
		Platform:String::new(),
		Profile:String::new(),
		Owner:Owner.to_string(),
		Lifecycle:String::from("Declared"),
		Supported_Schemas:Vec::new(),
		Instances:vec![Specification.Program.display().to_string()],
		Capabilities:Vec::new(),
		Coverage:String::from("Supported"),
		Support_Score:100,
		Status:String::from("Declared"),
		Verification:String::from("Static"),
		Provenance:String::from("Hosted::Process::Specification"),
		Weight:1,
	}
}

/// Typed process relation edges (all canonical `Link<R>` containers).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Edges {
	/// Process -> instance `Hosts` links.
	pub Hosts:Vec<crate::Notice::Link<crate::Notice::Hosts>>,
	/// Process -> schema `Supports` links.
	pub Supports:Vec<crate::Notice::Link<crate::Notice::Supports>>,
	/// Process -> instance `Runs` links.
	pub Runs:Vec<crate::Notice::Link<crate::Notice::Runs>>,
	/// Process -> owner `Owns` links.
	pub Owns:Vec<crate::Notice::Link<crate::Notice::Owns>>,
}

/// Projects process rows onto typed `Hosts`/`Supports`/`Runs`/`Owns` links.
pub fn Edges_Of(Rows:&[Row]) -> Edges {
	let mut Out = Edges::default();
	for Row in Rows {
		let From = Row.ID.clone();
		Out.Owns.push(crate::Notice::Link::<crate::Notice::Owns>::New(From.clone(), format!("Owner/{}", Row.Owner), Row.Owner.clone()));
		for Instance in &Row.Instances {
			Out.Hosts.push(crate::Notice::Link::<crate::Notice::Hosts>::New(From.clone(), format!("Instance/{Instance}"), Instance.clone()));
			Out.Runs.push(crate::Notice::Link::<crate::Notice::Runs>::New(From.clone(), format!("Run/{Instance}"), Instance.clone()));
		}
		for Schema in &Row.Supported_Schemas {
			Out.Supports.push(crate::Notice::Link::<crate::Notice::Supports>::New(From.clone(), format!("Schema/{Schema}"), Schema.clone()));
		}
	}
	Out
}

/// Refuses a row set that does not cover every required schema or contains a disabled process.
pub fn Coverage_Gate(Rows:&[Row], Required_Schemas:&[&str]) -> Result<(), String> {
	for Row in Rows {
		Row.Validate()?;
		if Row.Coverage == "Disabled" || Row.Status == "Disabled" {
			return Err(format!("process `{}`: disabled process cannot pass the coverage gate", Row.ID));
		}
	}
	let Coverage = Coverage_Of(Rows);
	for Required in Required_Schemas {
		if !Coverage.Schemas_By_Process.contains_key(*Required) {
			return Err(format!("process coverage: required schema `{Required}` is not supported by any process"));
		}
	}
	Ok(())
}

/// One pipeline stage.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Stage {
	/// Process name executing this stage.
	pub Process:String,
	/// Input buffer schema name.
	pub Input_Buffer:String,
	/// Output buffer schema name.
	pub Output_Buffer:String,
}

/// One typed process pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Pipeline {
	/// Stable pipeline identity.
	pub ID:String,
	/// Ordered stages.
	pub Stages:Vec<Stage>,
	/// Input schema name.
	pub Input_Schema:String,
	/// Output schema name.
	pub Output_Schema:String,
}

impl Pipeline {
	/// Validates that every stage chains and that the pipeline output schema is produced.
	pub fn Validate(&self) -> Result<(), String> {
		if self.ID.trim().is_empty() {
			return Err(String::from("process pipeline: id must not be empty"));
		}
		let mut Current = self.Input_Schema.clone();
		for (Index, Stage) in self.Stages.iter().enumerate() {
			if Stage.Process.trim().is_empty() {
				return Err(format!("process pipeline `{}`: stage {Index} has no process", self.ID));
			}
			if Stage.Input_Buffer != Current {
				return Err(format!("process pipeline `{}`: stage {Index} reads `{}` but current buffer is `{Current}`", self.ID, Stage.Input_Buffer));
			}
			Current = Stage.Output_Buffer.clone();
		}
		if Current != self.Output_Schema {
			return Err(format!("process pipeline `{}`: final buffer `{Current}` disagrees with output schema `{}`", self.ID, self.Output_Schema));
		}
		Ok(())
	}
}