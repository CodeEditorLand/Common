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
//!   `Hosted::Process::Specification::Specification` onto the same row; `From_Process_Label`
//!   maps one `Hosted::ProcessKind` classification label onto a process kind;
//!   `From_Child_Specification` maps one supervisor child specification onto
//!   the same row.
//! - `Coverage_Of`, `Coverage_Gate`, `Processes_For_Schema`,
//!   `Supported_Schemas` derive per-process support coverage and
//!   schema-to-process index from rows. `Catalog_Of`/`Catalog_Summary` measure
//!   per-process and per-schema coverage for the catalog view, and
//!   `Aggregate_By_Capability` groups processes by capability.
//! - `Edges_Of` projects process rows to canonical `crate::Notice::Link<R>`
//!   relations (`Hosts`, `Supports`, `Runs`, `Owns`); `Pipeline` models a typed
//!   process pipeline whose stages chain input/output schema buffers;
//!   `Graph_Of` builds the typed process graph `Graph { Nodes, Edges, Coverage,
//!   Capabilities }` and `Graph::Validate` refuses duplicate node identities,
//!   drift between nodes and edges, invalid coverage and missing required
//!   schemas.
//! - `Process` is not a parallel root: every row is a `Notice<ProcessKind>`
//!   body and every edge is a `Link<R>` container.
//!
//! ## Limits
//!
//! - Pure in-memory rows and checks; process derivation stays in Rest/Maintain.

/// One typed process descriptor row: a VS Code or Land process and the schemas
/// it supports.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Row {
	/// Stable process identity.
	pub ID: String,

	/// Process name.
	pub Name: String,

	/// Process kind (`Main`, `Renderer`, `ExtensionHost`, `Shared`, `Utility`,
	/// `Webview`, `External`, `Daemon`).
	pub Kind: String,

	/// Platform/flavor label.
	pub Platform: String,

	/// Build profile label.
	pub Profile: String,

	/// Owning plane (`Rust`, `StockTS`, `Node`, `External`).
	pub Owner: String,

	/// Lifecycle label.
	pub Lifecycle: String,

	/// Schema names this process supports.
	pub Supported_Schemas: Vec<String>,

	/// Instance identities hosted by this process.
	pub Instances: Vec<String>,

	/// Capability labels owned by this process.
	pub Capabilities: Vec<String>,

	/// Coverage label (`Supported`, `Partial`, `Disabled`, `Unsupported`).
	pub Coverage: String,

	/// Support score (0..=100).
	pub Support_Score: u32,

	/// Status label.
	pub Status: String,

	/// Verification label.
	pub Verification: String,

	/// Provenance label (upstream process model version/digest).
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// Canonical process row alias (`Notice<ProcessKind>` body).
pub type ProcessRow = Row;

/// Process kind labels a process row may carry.
pub const Kinds: &[&str] = &[
	"Main",
	"Renderer",
	"ExtensionHost",
	"Shared",
	"Utility",
	"Webview",
	"External",
	"Daemon",
	"Child",
];

/// Coverage vocabulary a process row may carry.
pub const Coverage_Labels: &[&str] =
	&["Supported", "Partial", "Disabled", "Unsupported"];

impl Row {
	/// Validates process identity, kind, owner and positive weight.
	pub fn Validate(&self) -> Result<(), String> {
		if self.ID.trim().is_empty()
			|| self.Name.trim().is_empty()
			|| self.Kind.trim().is_empty()
			|| self.Owner.trim().is_empty()
		{
			return Err(format!(
				"process `{}`: id, name, kind and owner must be non-empty",
				self.ID
			));
		}

		if self.Weight == 0 {
			return Err(format!(
				"process `{}`: weight must be positive",
				self.ID
			));
		}

		Ok(())
	}
}

/// Aggregated per-process support coverage.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Coverage {
	/// Total process rows.
	pub Total: usize,

	/// Supported processes.
	pub Supported: usize,

	/// Unsupported processes.
	pub Unsupported: usize,

	/// Explicitly disabled processes.
	pub Disabled: usize,

	/// Counts by process name.
	pub By_Process: std::collections::BTreeMap<String, usize>,

	/// Counts by owner label.
	pub By_Owner: std::collections::BTreeMap<String, usize>,

	/// Counts by process kind.
	pub By_Kind: std::collections::BTreeMap<String, usize>,

	/// Schema name -> process names supporting it.
	pub Schemas_By_Process: std::collections::BTreeMap<String, Vec<String>>,

	/// Weighted support score (0..=100).
	pub Weighted_Support: f64,
}

/// Computes per-process support coverage and schema-to-process index.
pub fn Coverage_Of(Rows: &[Row]) -> Coverage {
	let mut Out = Coverage::default();

	let mut Weight_Sum: u128 = 0;

	let mut Score_Sum: u128 = 0;

	for Row in Rows {
		Out.Total += 1;

		*Out.By_Process.entry(Row.Name.clone()).or_insert(0) += 1;
		*Out.By_Owner.entry(Row.Owner.clone()).or_insert(0) += 1;
		*Out.By_Kind.entry(Row.Kind.clone()).or_insert(0) += 1;
		let Disabled = Row.Coverage == "Disabled" || Row.Status == "Disabled";

		if Disabled {
			Out.Disabled += 1;
		} else if Row.Coverage == "Supported" || Row.Support_Score > 0 {
			Out.Supported += 1;
		} else {
			Out.Unsupported += 1;
		}

		if !Disabled {
			Weight_Sum += u128::from(Row.Weight);

			Score_Sum += u128::from(Row.Weight) * u128::from(Row.Support_Score);
		}

		for Schema in &Row.Supported_Schemas {
			let Entry =
				Out.Schemas_By_Process.entry(Schema.clone()).or_default();

			if !Entry.contains(&Row.Name) {
				Entry.push(Row.Name.clone());
			}
		}
	}

	for Names in Out.Schemas_By_Process.values_mut() {
		Names.sort();
	}

	if Weight_Sum > 0 {
		Out.Weighted_Support = (Score_Sum as f64) / (Weight_Sum as f64);
	}

	Out
}

/// Process names that support the named schema.
pub fn Processes_For_Schema(Rows: &[Row], Schema_Name: &str) -> Vec<String> {
	let Coverage = Coverage_Of(Rows);

	Coverage.Schemas_By_Process.get(Schema_Name).cloned().unwrap_or_default()
}

/// The schemas a process supports.
pub fn Supported_Schemas(Row: &Row) -> &[String] {
	Row.Supported_Schemas.as_slice()
}

/// Builds one typed process row from a name, kind and owning plane.
pub fn From_Process_Kind(Name: &str, Kind: &str, Owner: &str) -> Row {
	Row {
		ID: format!("process/{Name}"),

		Name: Name.to_string(),

		Kind: Kind.to_string(),

		Platform: String::new(),

		Profile: String::new(),

		Owner: Owner.to_string(),

		Lifecycle: String::from("Declared"),

		Supported_Schemas: Vec::new(),

		Instances: Vec::new(),

		Capabilities: Vec::new(),

		Coverage: String::from("Supported"),

		Support_Score: 100,

		Status: String::from("Declared"),

		Verification: String::from("Static"),

		Provenance: String::from("Common::Surface::Process"),

		Weight: 1,
	}
}

/// Maps one `Hosted::ProcessKind` classification label onto a process kind.
pub fn Kind_Of_Label(Label: &str) -> &'static str {
	match Label {
		"RPC" => "ExtensionHost",

		"Child" => "External",

		"Worker" => "Utility",

		"MessagePort" => "Shared",

		"CDP" | "Renderer" => "Renderer",

		_ => "Main",
	}
}

/// Builds one typed process row from a `Hosted::ProcessKind` classification
/// label.
pub fn From_Process_Label(Label: &str, Name: &str, Owner: &str) -> Row {
	From_Process_Kind(Name, Kind_Of_Label(Label), Owner)
}

/// Converts one Hosted process specification into a typed Process row.
pub fn From_Specification(
	ID: &str,

	Name: &str,

	Specification: &Hosted::Process::Specification::Specification,

	Owner: &str,
) -> Row {
	Row {
		ID: ID.to_string(),

		Name: Name.to_string(),

		Kind: String::from("External"),

		Platform: String::new(),

		Profile: String::new(),

		Owner: Owner.to_string(),

		Lifecycle: String::from("Declared"),

		Supported_Schemas: Vec::new(),

		Instances: vec![Specification.Program.display().to_string()],

		Capabilities: Vec::new(),

		Coverage: String::from("Supported"),

		Support_Score: 100,

		Status: String::from("Declared"),

		Verification: String::from("Static"),

		Provenance: String::from("Hosted::Process::Specification::Specification"),

		Weight: 1,
	}
}

/// Converts one supervised child specification into a typed Process row.
pub fn From_Child_Specification(
	ID: &str,

	Name: &str,

	Specification: &Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification,

	Owner: &str,
) -> Row {
	Row {
		ID: ID.to_string(),

		Name: Name.to_string(),

		Kind: String::from("Child"),

		Platform: String::new(),

		Profile: String::new(),

		Owner: Owner.to_string(),

		Lifecycle: String::from("Supervised"),

		Supported_Schemas: Vec::new(),

		Instances: vec![Specification.Command.Program.display().to_string()],

		Capabilities: vec![String::from("Supervised")],

		Coverage: String::from("Supported"),

		Support_Score: 100,

		Status: String::from("Declared"),

		Verification: String::from("Static"),

		Provenance: String::from(
			"Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification",
		),

		Weight: 1,
	}
}

/// Typed process relation edges (all canonical `Link<R>` containers).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Edges {
	/// Process -> instance `Hosts` links.
	pub Hosts: Vec<crate::Notice::Link<crate::Notice::Hosts>>,

	/// Process -> schema `Supports` links.
	pub Supports: Vec<crate::Notice::Link<crate::Notice::Supports>>,

	/// Process -> instance `Runs` links.
	pub Runs: Vec<crate::Notice::Link<crate::Notice::Runs>>,

	/// Process -> owner `Owns` links.
	pub Owns: Vec<crate::Notice::Link<crate::Notice::Owns>>,
}

/// Projects process rows onto typed `Hosts`/`Supports`/`Runs`/`Owns` links.
pub fn Edges_Of(Rows: &[Row]) -> Edges {
	let mut Out = Edges::default();

	for Row in Rows {
		let From = Row.ID.clone();

		Out.Owns.push(crate::Notice::Link::<crate::Notice::Owns>::New(
			From.clone(),
			format!("Owner/{}", Row.Owner),
			Row.Owner.clone(),
		));

		for Instance in &Row.Instances {
			Out.Hosts.push(crate::Notice::Link::<crate::Notice::Hosts>::New(
				From.clone(),
				format!("Instance/{Instance}"),
				Instance.clone(),
			));

			Out.Runs.push(crate::Notice::Link::<crate::Notice::Runs>::New(
				From.clone(),
				format!("Run/{Instance}"),
				Instance.clone(),
			));
		}

		for Schema in &Row.Supported_Schemas {
			Out.Supports.push(
				crate::Notice::Link::<crate::Notice::Supports>::New(
					From.clone(),
					format!("Schema/{Schema}"),
					Schema.clone(),
				),
			);
		}
	}

	Out
}

/// Groups process names by capability label.
pub fn Aggregate_By_Capability(
	Rows: &[Row],
) -> std::collections::BTreeMap<String, Vec<String>> {
	let mut Out: std::collections::BTreeMap<String, Vec<String>> =
		std::collections::BTreeMap::new();

	for Row in Rows {
		for Capability in &Row.Capabilities {
			let Entry = Out.entry(Capability.clone()).or_default();

			if !Entry.contains(&Row.Name) {
				Entry.push(Row.Name.clone());
			}
		}
	}

	for Names in Out.values_mut() {
		Names.sort();
	}

	Out
}

/// One catalog coverage entry for a process or a schema.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CatalogEntry {
	/// Process or schema name.
	pub Subject: String,

	/// Catalog scope (`Process` or `Schema`).
	pub Scope: String,

	/// Processes contributing to this entry.
	pub Processes: Vec<String>,

	/// Aggregated coverage label.
	pub Coverage: String,

	/// Aggregated support score (0..=100).
	pub Support_Score: u32,

	/// Portable weight (row weight or supporting process count).
	pub Weight: u32,
}

/// Per-process and per-schema coverage measurement over process rows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Catalog {
	/// One entry per process.
	pub Processes: Vec<CatalogEntry>,

	/// One entry per supported schema.
	pub Schemas: Vec<CatalogEntry>,
}

/// Measures per-process and per-schema coverage from process rows.
pub fn Catalog_Of(Rows: &[Row]) -> Catalog {
	let Coverage = Coverage_Of(Rows);

	let Processes: Vec<CatalogEntry> = Rows
		.iter()
		.map(|Row| {
			CatalogEntry {
				Subject: Row.Name.clone(),
				Scope: String::from("Process"),
				Processes: vec![Row.Name.clone()],
				Coverage: Row.Coverage.clone(),
				Support_Score: Row.Support_Score,
				Weight: Row.Weight,
			}
		})
		.collect();

	let Schemas: Vec<CatalogEntry> = Coverage
		.Schemas_By_Process
		.iter()
		.map(|(Schema, Names)| {
			let Supporting: Vec<&Row> =
				Rows.iter().filter(|Row| Names.contains(&Row.Name)).collect();

			let Total: u64 =
				Supporting.iter().map(|Row| u64::from(Row.Support_Score)).sum();

			let Score = match Supporting.is_empty() {
				true => 0,
				false => (Total / Supporting.len() as u64) as u32,
			};

			let Supported =
				Supporting.iter().all(|Row| Row.Coverage == "Supported");

			CatalogEntry {
				Subject: Schema.clone(),
				Scope: String::from("Schema"),
				Processes: Names.clone(),
				Coverage: match Supported {
					true => String::from("Supported"),
					false => String::from("Partial"),
				},
				Support_Score: Score,
				Weight: Supporting.len() as u32,
			}
		})
		.collect();

	Catalog { Processes, Schemas }
}

/// Renders one tab-free catalog coverage summary line.
pub fn Catalog_Summary(Catalog: &Catalog) -> String {
	format!(
		"catalog processes={} schemas={} supported={} partial={}",
		Catalog.Processes.len(),
		Catalog.Schemas.len(),
		Catalog
			.Schemas
			.iter()
			.filter(|Each| Each.Coverage == "Supported")
			.count(),
		Catalog
			.Schemas
			.iter()
			.filter(|Each| Each.Coverage == "Partial")
			.count()
	)
}

/// Typed process graph: node rows plus their canonical `Link<R>` edges.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Graph {
	/// Process node rows.
	pub Nodes: Vec<Row>,

	/// Canonical process edges derived from the node rows.
	pub Edges: Edges,

	/// Per-process and schema coverage of the node rows.
	pub Coverage: Coverage,

	/// Capability-to-process grouping of the node rows.
	pub Capabilities: std::collections::BTreeMap<String, Vec<String>>,
}

/// Builds the typed process graph from process rows.
pub fn Graph_Of(Rows: &[Row]) -> Graph {
	Graph {
		Nodes: Rows.to_vec(),

		Edges: Edges_Of(Rows),

		Coverage: Coverage_Of(Rows),

		Capabilities: Aggregate_By_Capability(Rows),
	}
}

impl Graph {
	/// Validates unique node identities, node invariants, edge drift and
	/// coverage.
	pub fn Validate(&self, Required_Schemas: &[&str]) -> Result<(), String> {
		let mut Seen: std::collections::BTreeSet<&str> =
			std::collections::BTreeSet::new();

		for Row in &self.Nodes {
			if !Seen.insert(Row.ID.as_str()) {
				return Err(format!(
					"process graph: duplicate process id `{}`",
					Row.ID
				));
			}
		}

		Coverage_Gate(&self.Nodes, Required_Schemas)?;

		if self.Edges != Edges_Of(&self.Nodes) {
			return Err(String::from(
				"process graph: edges disagree with the node rows",
			));
		}

		Ok(())
	}
}

/// Refuses a row set that does not cover every required schema or contains a
/// disabled process.
pub fn Coverage_Gate(
	Rows: &[Row],

	Required_Schemas: &[&str],
) -> Result<(), String> {
	let mut Seen: std::collections::BTreeSet<&str> =
		std::collections::BTreeSet::new();

	for Row in Rows {
		Row.Validate()?;

		if !Seen.insert(Row.ID.as_str()) {
			return Err(format!("process `{}`: duplicate process id", Row.ID));
		}

		if !Coverage_Labels.contains(&Row.Coverage.as_str()) {
			return Err(format!(
				"process `{}`: unknown coverage `{}`",
				Row.ID, Row.Coverage
			));
		}

		if Row.Support_Score > 100 {
			return Err(format!(
				"process `{}`: support score {} exceeds 100",
				Row.ID, Row.Support_Score
			));
		}

		if Row.Coverage == "Disabled" || Row.Status == "Disabled" {
			return Err(format!(
				"process `{}`: disabled process cannot pass the coverage gate",
				Row.ID
			));
		}

		if Row.Coverage == "Supported" && Row.Support_Score == 0 {
			return Err(format!(
				"process `{}`: supported process needs a positive support score",
				Row.ID
			));
		}

		for Schema in &Row.Supported_Schemas {
			if !Required_Schemas.is_empty()
				&& !Required_Schemas.contains(&Schema.as_str())
			{
				return Err(format!(
					"process `{}`: schema `{Schema}` is not a known process schema",
					Row.ID
				));
			}
		}
	}

	let Coverage = Coverage_Of(Rows);

	for Required in Required_Schemas {
		if !Coverage.Schemas_By_Process.contains_key(*Required) {
			return Err(format!(
				"process coverage: required schema `{Required}` is not supported by any process"
			));
		}
	}

	Ok(())
}

/// One pipeline stage.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Stage {
	/// Process name executing this stage.
	pub Process: String,

	/// Input buffer schema name.
	pub Input_Buffer: String,

	/// Output buffer schema name.
	pub Output_Buffer: String,
}

/// One typed process pipeline.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Pipeline {
	/// Stable pipeline identity.
	pub ID: String,

	/// Ordered stages.
	pub Stages: Vec<Stage>,

	/// Input schema name.
	pub Input_Schema: String,

	/// Output schema name.
	pub Output_Schema: String,
}

impl Pipeline {
	/// Validates that every stage chains and that the pipeline output schema is
	/// produced.
	pub fn Validate(&self) -> Result<(), String> {
		if self.ID.trim().is_empty() {
			return Err(String::from("process pipeline: id must not be empty"));
		}

		let mut Current = self.Input_Schema.clone();

		for (Index, Stage) in self.Stages.iter().enumerate() {
			if Stage.Process.trim().is_empty() {
				return Err(format!(
					"process pipeline `{}`: stage {Index} has no process",
					self.ID
				));
			}

			if Stage.Input_Buffer != Current {
				return Err(format!(
					"process pipeline `{}`: stage {Index} reads `{}` but current buffer is `{Current}`",
					self.ID, Stage.Input_Buffer
				));
			}

			Current = Stage.Output_Buffer.clone();
		}

		if Current != self.Output_Schema {
			return Err(format!(
				"process pipeline `{}`: final buffer `{Current}` disagrees with output schema `{}`",
				self.ID, self.Output_Schema
			));
		}

		Ok(())
	}
}
