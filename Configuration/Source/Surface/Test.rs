//! # Surface::Test: behavior tests for the Surface domain: Container/Notice contracts, laws and invariants
//!
//! Behavior tests for the Surface domain: Container/Notice contracts, laws,
//! invariants, edge/error/fallback/ownership/coverage semantics. No literal or
//! snapshot tests.

fn Sample(
	Kind: Kind::Enum,

	Pattern: Pattern::Enum,

	Shape: &str,

	Member: &str,
) -> Descriptor::Struct {
	Descriptor::Struct {
		ID: Validate::Key(Kind, Shape, Member),

		Kind,

		Pattern,

		Shape: Shape.to_string(),

		Member: Member.to_string(),

		TypeSignature: format!("{Member}(): string"),

		Direction: "ClientToHost".to_string(),

		Request: "string".to_string(),

		Response: "string".to_string(),

		Event: "None".to_string(),

		Stream: "None".to_string(),

		Handle: "None".to_string(),

		Key: "string".to_string(),

		Codec: match Pattern {
			Pattern::Enum::LocalOnly | Pattern::Enum::Derivation => {
				"None".to_string()
			},

			_ => "Hosted::Boundary".to_string(),
		},

		Owner: "StockRenderer".to_string(),

		ReplyPolicy: match Pattern {
			Pattern::Enum::LocalOnly | Pattern::Enum::Derivation => {
				"None".to_string()
			},

			_ => "AwaitRenderer".to_string(),
		},

		EffectPolicy: "None".to_string(),

		Guard: "OwnerGate".to_string(),

		SessionScope: match Pattern {
			Pattern::Enum::LocalOnly | Pattern::Enum::Derivation => {
				"Stateless".to_string()
			},

			_ => "Session".to_string(),
		},

		Capability: "TierMainThread".to_string(),

		Tier: "Stock".to_string(),

		Provenance: "Maintain.DeriveTransport.SurfaceDescriptor@1".to_string(),

		Certificate: "Test".to_string(),

		Tests: "Surface::Test".to_string(),

		Family: "sample".to_string(),

		Source: "Element/Common/Configuration/Source/Surface/Test.rs"
			.to_string(),

		State: State::Lifecycle::Enum::Verified,

		Implementation: State::Implementation::Enum::Stock,

		Verification: State::Verification::Enum::Static,

		Weight: 1,

		Tile: String::new(),

		Match: String::new(),

		Provider: "DefaultProvider".to_string(),

		RowState: "Descriptor".to_string(),
	}
}

fn Closed(
	Kind: Kind::Enum,

	Pattern: Pattern::Enum,

	Shape: &str,

	Member: &str,
) -> Descriptor::Struct {
	Sample(Kind, Pattern, Shape, Member)
}

#[test]
fn Descriptor_Rejects_Missing_Owner_And_Duplicate_Address() {
	let mut Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	Validate::Descriptor(&Row).expect("sample validates");

	Row.Owner = String::new();

	assert!(
		Validate::Descriptor(&Row).is_err(),
		"missing owner must be refused"
	);

	let First = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	assert!(
		Validate::Rows(&[First.clone(), First]).is_err(),
		"duplicate address must be refused"
	);
}

#[test]
fn Local_Only_Requires_No_Transport_Codec() {
	let Row = Closed(
		Kind::Enum::UserInterfaceLocalOnly,
		Pattern::Enum::LocalOnly,
		"editor",
		"open",
	);

	Validate::Descriptor(&Row).expect("local-only validates");

	let mut Wrong = Row.clone();

	Wrong.Codec = "Hosted::Boundary".to_string();

	assert!(
		Validate::Descriptor(&Wrong).is_err(),
		"local-only transport codec must be refused"
	);
}

#[test]
fn Measurement_Counts_Disabled_Separately_From_Missing() {
	let mut Disabled = Closed(
		Kind::Enum::Provider,
		Pattern::Enum::ProviderRegistration,
		"language-provider",
		"register",
	);

	Disabled.Implementation = State::Implementation::Enum::Disabled;

	Disabled.State = State::Lifecycle::Enum::Declared;

	Disabled.Verification = State::Verification::Enum::None;

	let Rows = vec![
		Closed(
			Kind::Enum::MainThreadProtocol,
			Pattern::Enum::RequestResponse,
			"MainThreadThing",
			"doIt",
		),
		Disabled,
	];

	let Measured = Measurement::Struct::Count(&Rows);

	assert_eq!(Measured.Total, 2);

	assert_eq!(
		Measured.Disabled.Value(),
		1,
		"disabled rows are counted separately"
	);

	assert_eq!(
		Measured.Missing_Or_Stub, 0,
		"disabled rows are never Missing or Stub"
	);

	assert_eq!(Measured.ByKind.get("MainThreadProtocol").copied(), Some(1));

	assert_eq!(Measured.ByKind.get("Provider").copied(), Some(1));
}

#[test]
fn Bridge_Specializes_Surface_For_Communication() {
	let Row = Closed(
		Kind::Enum::HostBoundaryIPC,
		Pattern::Enum::RequestResponse,
		"IPC/commands",
		"execute",
	);

	let Bridge = Runtime::Bridge::<Pattern::RequestResponse>::New(
		Row,
		"TauriIPC".to_string(),
	);

	assert_eq!(Bridge.Surface().Describe().Owner, "StockRenderer");

	assert!(
		Bridge.Surface().Route().is_some(),
		"routed descriptor yields a route identity"
	);

	assert!(
		Bridge.Notice().Validate().is_ok(),
		"canonical Notice row validates through the Kind hook"
	);

	Bridge.Close();
}

#[test]
fn Notice_Row_Validates_Through_Descriptor_Hook() {
	let Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	let Notice = crate::Notice::SurfaceDescriptor::From_Body(
		Row.ID.clone(),
		Row.clone(),
	);

	assert!(Notice.Validate().is_ok());

	assert!(Validate::Notice_Row(&Notice).is_ok());

	assert_eq!(Notice.Project().ID, Row.ID);

	let mut Wrong = Row;

	Wrong.ID = String::from("not-the-address");

	assert!(
		Validate::Descriptor(&Wrong).is_err(),
		"identity must be the canonical typed address"
	);
}

#[test]
fn Gap_Classify_Derives_Open_Gap_And_Closure_Steps() {
	let mut Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	Row.State = State::Lifecycle::Enum::Described;

	Row.Implementation = State::Implementation::Enum::Missing;

	Row.Verification = State::Verification::Enum::None;

	assert!(Gap::Is_Gap(&Row));

	let Gap = Gap::Of(&Row).expect("open gap");

	assert!(!Gap.Steps.is_empty(), "open gap must carry closure steps");

	assert_eq!(Gap::Collect(&[Row.clone()]).len(), 1);

	let mut Disabled = Row.clone();

	Disabled.Implementation = State::Implementation::Enum::Disabled;

	assert!(Gap::Is_Disabled(&Disabled));

	assert!(
		Gap::Of(&Disabled).is_none(),
		"disabled row is an owned decision, never a gap"
	);
}

#[test]
fn Conform_Rejects_Hand_Defined_Source_And_Duplicate_Address() {
	assert!(!Validate::Conform::Is_Derived_Source("Hand"));

	assert!(Validate::Conform::Is_Derived_Source(
		"Element/Common/Configuration/Source/Surface/Test.rs"
	));

	let mut Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	Row.Source = "Hand".to_string();

	assert!(
		Validate::Conform::Rows(&[Row]).is_err(),
		"hand-defined source must be refused"
	);

	let First = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	assert!(
		Validate::Conform::Rows(&[First.clone(), First]).is_err(),
		"duplicate address must be refused"
	);
}

#[test]
fn Conform_Rejects_Verified_Row_With_Pending_Anchors() {
	let mut Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	Row.Tests = "Pending".to_string();

	assert!(
		Validate::Conform::Descriptor(&Row).is_err(),
		"verified row with pending tests must be refused"
	);

	let mut NoEvidence = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	NoEvidence.Verification = State::Verification::Enum::None;

	assert!(
		Validate::Conform::Descriptor(&NoEvidence).is_err(),
		"verified row without verification evidence must be refused"
	);
}

#[test]
fn Conform_Rejects_Disabled_Row_With_Verification() {
	let mut Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	Row.Implementation = State::Implementation::Enum::Disabled;

	Row.State = State::Lifecycle::Enum::Declared;

	Row.Verification = State::Verification::Enum::Static;

	assert!(
		Validate::Conform::Descriptor(&Row).is_err(),
		"disabled row must stay below Reachable with verification None"
	);
}

#[test]
fn Coverage_Requires_Exactly_One_Row_Per_Boundary_Member() {
	let Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	let Required =
		[(Kind::Enum::MainThreadProtocol, "MainThreadThing", "doIt")];

	assert!(Validate::Coverage(&[Row.clone()], &Required).is_ok());

	assert!(
		Validate::Coverage(&[], &Required).is_err(),
		"missing boundary member must be refused"
	);

	assert!(
		Validate::Coverage(&[Row.clone(), Row], &Required).is_err(),
		"more than one row must be refused"
	);
}

#[test]
fn Operation_Rejects_Disabled_And_Unimplemented_Execution() {
	let mut Row = Closed(
		Kind::Enum::HostBoundaryIPC,
		Pattern::Enum::RequestResponse,
		"IPC/commands",
		"execute",
	);

	Row.State = State::Lifecycle::Enum::Described;

	Row.Implementation = State::Implementation::Enum::Missing;

	Row.Verification = State::Verification::Enum::None;

	let Surface = Runtime::Surface::<Pattern::RequestResponse>::New(Row);

	assert!(
		Operation::Execute(&Surface, String::new(), |_Surface, _Request| {
			Ok(String::new())
		})
		.is_err(),
		"unimplemented surface must refuse execution"
	);

	assert!(
		Operation::Verify(&Surface).is_err(),
		"surface with an open gap must refuse verification"
	);

	let mut Disabled = Closed(
		Kind::Enum::HostBoundaryIPC,
		Pattern::Enum::RequestResponse,
		"IPC/commands",
		"execute",
	);

	Disabled.Implementation = State::Implementation::Enum::Disabled;

	Disabled.State = State::Lifecycle::Enum::Declared;

	Disabled.Verification = State::Verification::Enum::None;

	let Surface = Runtime::Surface::<Pattern::RequestResponse>::New(Disabled);

	assert!(
		Operation::Route(&Surface).is_err(),
		"disabled surface must refuse routing"
	);
}

#[test]
fn Report_Separates_Closed_Disabled_And_Open_Gaps() {
	let Closed_Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	let mut Disabled = Closed(
		Kind::Enum::Provider,
		Pattern::Enum::ProviderRegistration,
		"language-provider",
		"register",
	);

	Disabled.Implementation = State::Implementation::Enum::Disabled;

	Disabled.State = State::Lifecycle::Enum::Declared;

	Disabled.Verification = State::Verification::Enum::None;

	let mut Open = Closed(
		Kind::Enum::HostBoundaryIPC,
		Pattern::Enum::RequestResponse,
		"IPC/commands",
		"execute",
	);

	Open.State = State::Lifecycle::Enum::Described;

	Open.Implementation = State::Implementation::Enum::Missing;

	Open.Verification = State::Verification::Enum::None;

	let Report = Report::SurfaceReportRow::Of(&[Closed_Row, Disabled, Open]);

	assert_eq!(
		Report.Closed + Report.Disabled + Report.Gaps,
		Report.Total,
		"report partitions every row exactly once"
	);

	assert_eq!(Report.Disabled, 1);

	assert_eq!(Report.Gaps, 1);

	assert!(Report.Support_Score <= 100.0);

	assert!(Report.Summary().contains("notice-report"));
}

#[test]
fn Gap_Graph_Rejects_Hand_Defined_Source_And_Missing_Edge_Source() {
	let Rows = vec![Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	)];

	let Graph =
		Gap::Graph::Build(&Rows).expect("valid rows build the closure graph");

	assert!(Gap::Graph::Evaluate(&Graph).is_ok());

	let mut Hand = Rows.clone();

	Hand[0].Source = "Hand".to_string();

	assert!(
		Gap::Graph::Build(&Hand).is_err(),
		"hand-defined source must be refused"
	);

	let mut Broken = Graph;

	Broken.Owns.push(crate::Notice::Link::<crate::Notice::Owns>::New(
		String::from("Missing/Source"),
		String::from("Owner/StockRenderer"),
		String::from("StockRenderer"),
	));

	assert!(
		Gap::Graph::Validate(&Broken).is_err(),
		"edge with a missing source node must be refused"
	);
}

#[test]
fn TypeShape_Catalog_Describes_Core_Types_And_Closes_Gaps() {
	let Catalog = Full_Catalog();

	assert!(Catalog.Validate().is_ok());

	assert!(Catalog.Coverage().is_ok());

	let Rows = Catalog.Describe();

	assert_eq!(Rows.len(), Catalog.Count());

	assert!(Validate::Rows(&Rows).is_ok());

	assert!(Validate::Conform::Rows(&Rows).is_ok());

	assert!(Catalog.Gaps().is_empty(), "closed catalog carries zero gaps");

	let Score = Catalog.Measure().Support_Score.Value();

	assert!(
		Score > 0.0 && Score <= 100.0,
		"closed catalog carries a positive weighted support score"
	);

	let Notices = Catalog.To_Notices();

	assert_eq!(Notices.len(), Catalog.Count());

	assert!(
		Notices[0].Validate().is_ok(),
		"projected Notice row validates through its Kind hook"
	);

	assert!(Catalog.Render_Rust().contains("ShapeDescription"));

	assert!(Catalog.Render_Ts().contains("TYPE_SHAPE_COUNT"));
}

#[test]
fn TypeShape_Coverage_Rejects_Missing_Core_Type() {
	let mut Catalog = Full_Catalog();

	Catalog.Rows.retain(|Each| Each.Name != "Surface");

	assert!(
		Catalog.Coverage().is_err(),
		"missing core framework type must fail coverage"
	);
}

#[test]
fn TypeShape_Validation_Rejects_Duplicate_Identity() {
	let mut Catalog = Full_Catalog();

	let Duplicate = Catalog.Rows[0].clone();

	Catalog.Rows.push(Duplicate);

	assert!(
		Catalog.Validate().is_err(),
		"duplicate shape identity must be refused"
	);
}

#[test]
fn TypeShape_Validation_Rejects_Mismatched_Member_Kind() {
	let mut Catalog = Full_Catalog();

	Catalog.Rows[0].Kind = TypeShape::ShapeDescriptionKind::Enum::Enum;

	Catalog.Rows[0].Members[0].Kind =
		TypeShape::ShapeDescriptionKind::Enum::Field;

	assert!(
		Catalog.Validate().is_err(),
		"member kind must agree with shape kind"
	);
}

#[test]
fn TypeShape_Open_Gap_Gets_Closure_Steps() {
	let Catalog = TypeShape::DescriptionCatalog::New(vec![Shape_Description(
		"Surface",
		TypeShape::ShapeDescriptionKind::Enum::Struct,
	)]);

	let mut Rows = Catalog.Describe();

	Rows[0].Implementation = State::Implementation::Enum::Missing;

	Rows[0].State = State::Lifecycle::Enum::Described;

	Rows[0].Verification = State::Verification::Enum::None;

	let Gaps = Gap::Collect(&Rows);

	assert_eq!(Gaps.len(), 1);

	assert!(!Gaps[0].Steps.is_empty(), "open gap must derive closure steps");
}

#[test]
fn TypeShape_Parse_RoundTrips_Closed_Kind_Samples() {
	for Sample in TypeShape::Samples() {
		let Actual = match Sample.Declaration {
			Some(Declaration) => {
				TypeShape::Parse::Declaration(
					"Sample",
					Declaration,
					Sample.Text,
				)
				.Kind()
			},

			None => TypeShape::Parse::Type_Ref(Sample.Text).Kind,
		};

		assert_eq!(
			Actual, Sample.Kind,
			"closed TypeKind sample must normalize to its own kind"
		);
	}
}

#[test]
fn TypeShape_Fact_Overlay_Reports_Removed_Shapes() {
	let mut Left = TypeShape::ShapeFactCatalog::New();

	Left.Push(TypeShape::Extract::Declaration(
		"Shape",
		TypeShape::DeclarationKind::Enum::Interface,
		"export interface Shape { value: string }",
		"Upstream.vscode.d.ts",
		"Maintain.DeriveTransport.TypeShape@1",
		1,
	));

	let mut Right = TypeShape::ShapeFactCatalog::New();

	Right.Push(TypeShape::Extract::Command(
		"workbench.action.open",
		"Upstream.Contribution",
		"Maintain.DeriveTransport.TypeShape@1",
		1,
	));

	let Diff = TypeShape::Diff(&Left, &Right);

	assert!(!Diff.Is_Empty());

	assert!(!Diff.Removed.is_empty(), "removed shape must be reported");

	let Overlay = TypeShape::Overlay(&Left, &Right, "1.90.0", "1.91.0");

	assert!(
		!Overlay.Compatible,
		"removed shape makes the overlay incompatible"
	);

	assert!(Validate::Version_Overlay(&Left, &Right, &Overlay).is_ok());

	assert!(
		Validate::Catalog(
			&Left,
			&[TypeShape::ShapeCategory::Enum::Declaration]
		)
		.is_ok()
	);

	assert!(
		Validate::Catalog(
			&Right,
			&[TypeShape::ShapeCategory::Enum::Declaration]
		)
		.is_err(),
		"missing required category must be refused"
	);
}

#[test]
fn Facet_Projection_Derives_Closed_Facet_Catalog() {
	let Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	let Facets = Facet::From_Descriptor_Row(&Row);

	assert_eq!(
		Facets.len(),
		crate::Notice::NoticeFacet::Enum::ALL.len(),
		"every closed facet family is projected"
	);

	assert!(Facet::Rows(&Facets).is_ok());

	assert!(Facet::Families().is_ok());

	let Collection = Facet::Collection_From_Descriptor_Row(&Row);

	assert_eq!(Collection.Len(), Facets.len());

	let Links = Facet::Links(&Facets);

	assert!(
		Links
			.iter()
			.all(|Each| Each.2 == crate::Notice::RelationKind::Enum::Contains)
	);

	let Inverse = Facet::PartOf_Links(&Facets);

	assert!(
		Inverse
			.iter()
			.all(|Each| Each.2 == crate::Notice::RelationKind::Enum::PartOf)
	);
}

#[test]
fn Facet_Validation_Rejects_Empty_Value() {
	let Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	let mut Facets = Facet::From_Descriptor_Row(&Row);

	Facets[0].Body.Value = String::new();

	assert!(
		Facet::Validate(&Facets[0]).is_err(),
		"empty facet value must be refused"
	);
}

#[test]
fn Channel_Projection_Maps_Descriptor_To_Core_Channel() {
	let Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	let Channel = Channel::From_Descriptor_Row(&Row);

	assert!(Channel::Validate(&Channel).is_ok());

	assert!(Channel::Families().is_ok());

	assert_eq!(
		Channel::Classify(&Row),
		Channel::ChannelKindEnum::MainThreadProtocol
	);

	assert_eq!(Channel::Rows_From_Descriptors(&[Row]).len(), 1);
}

#[test]
fn Process_Coverage_Gate_Rejects_Disabled_Process() {
	let Mapped = Process::From_Process_Kind("RPC", "ExtensionHost", "Node");

	assert_eq!(Mapped.Kind, "ExtensionHost");

	let mut Row = Mapped;

	Row.Supported_Schemas = vec![String::from("SurfaceDescriptor")];

	Row.Instances = vec![String::from("instance/one")];

	let Edges = Process::Edges_Of(&[Row.clone()]);

	assert_eq!(Edges.Hosts.len(), 1);

	assert_eq!(Edges.Supports.len(), 1);

	assert_eq!(Edges.Runs.len(), 1);

	assert_eq!(Edges.Owns.len(), 1);

	assert!(
		Process::Coverage_Gate(&[Row.clone()], &["SurfaceDescriptor"]).is_ok()
	);

	let mut Disabled = Row.clone();

	Disabled.Coverage = String::from("Disabled");

	assert!(
		Process::Coverage_Gate(&[Disabled], &["SurfaceDescriptor"]).is_err(),
		"disabled process must fail the coverage gate"
	);

	let mut Bad = Row;

	Bad.Supported_Schemas.clear();

	assert!(
		Process::Coverage_Gate(&[Bad], &["SurfaceDescriptor"]).is_err(),
		"missing required schema coverage must fail"
	);
}

#[test]
fn Process_Pipeline_Rejects_Broken_Stage_Chain() {
	let Pipeline = Process::Pipeline {
		ID: String::from("pipeline/main"),

		Stages: vec![Process::Stage {
			Process: String::from("Main"),

			Input_Buffer: String::from("SurfaceDescriptor"),

			Output_Buffer: String::from("SurfaceDescriptor"),
		}],

		Input_Schema: String::from("SurfaceDescriptor"),

		Output_Schema: String::from("SurfaceDescriptor"),
	};

	assert!(Pipeline.Validate().is_ok());

	let mut Bad = Pipeline;

	Bad.Output_Schema = String::from("Other");

	assert!(
		Bad.Validate().is_err(),
		"pipeline output schema must match the final stage buffer"
	);
}

#[test]
fn Process_Graph_Maps_Labels_Child_Specification_And_Measures_Catalog() {
	let Label = Process::From_Process_Label("RPC", "worker", "Node");

	assert_eq!(Label.Kind, "ExtensionHost");

	assert_eq!(Label.Name, "worker");

	assert_eq!(Process::Kind_Of_Label("Child"), "External");

	assert_eq!(Process::Kind_Of_Label("Worker"), "Utility");

	assert_eq!(Process::Kind_Of_Label("MessagePort"), "Shared");

	assert_eq!(Process::Kind_Of_Label("CDP"), "Renderer");

	assert_eq!(Process::Kind_Of_Label("InProcess"), "Main");

	let Command = Hosted::Process::Specification::Specification::New("node")
		.With_Arguments(["--version"]);

	let Child = Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification::New(
		"cocoon-extension-host",
		Command,
	);

	let Child_Row = Process::From_Child_Specification(
		"process/cocoon",
		"Cocoon",
		&Child,
		"Rust",
	);

	assert_eq!(Child_Row.Kind, "Child");

	assert_eq!(Child_Row.Instances, vec![String::from("node")]);

	assert!(Child_Row.Validate().is_ok());

	let mut Row = Process::From_Process_Label("RPC", "ExtensionHost", "Node");

	Row.Supported_Schemas = vec![
		String::from("MainThreadProtocol"),
		String::from("SurfaceDescriptor"),
	];

	Row.Instances = vec![String::from("instance/one")];

	Row.Capabilities = vec![String::from("Surface")];

	let Required = ["MainThreadProtocol", "SurfaceDescriptor"];

	let Graph = Process::Graph_Of(&[Row.clone()]);

	assert_eq!(Graph.Nodes.len(), 1);

	assert_eq!(Graph.Edges.Owns.len(), 1);

	assert_eq!(Graph.Edges.Hosts.len(), 1);

	assert_eq!(Graph.Edges.Supports.len(), 2);

	assert!(
		Graph.Validate(&Required).is_ok(),
		"valid process graph passes the coverage gate"
	);

	assert!(
		Graph.Capabilities.contains_key("Surface"),
		"capability grouping indexes the process"
	);

	let Catalog = Process::Catalog_Of(&[Row.clone()]);

	assert_eq!(Catalog.Processes.len(), 1);

	assert_eq!(Catalog.Schemas.len(), 2);

	assert!(Process::Catalog_Summary(&Catalog).contains("schemas=2"));

	let Duplicate = Process::Graph_Of(&[Row.clone(), Row.clone()]);

	assert!(
		Duplicate.Validate(&Required).is_err(),
		"duplicate process id must fail the graph gate"
	);

	let mut Unknown = Row.clone();

	Unknown.ID = String::from("process/unknown-schema");

	Unknown.Supported_Schemas = vec![String::from("UnknownSchema")];

	assert!(
		Process::Graph_Of(&[Unknown]).Validate(&Required).is_err(),
		"unknown schema must fail the graph gate"
	);

	let mut Score = Row.clone();

	Score.ID = String::from("process/score");

	Score.Support_Score = 101;

	assert!(
		Process::Graph_Of(&[Score]).Validate(&Required).is_err(),
		"support score above 100 must fail"
	);

	let mut Coverage = Row.clone();

	Coverage.ID = String::from("process/coverage");

	Coverage.Coverage = String::from("Bogus");

	assert!(
		Process::Coverage_Gate(&[Coverage], &[]).is_err(),
		"unknown coverage label must fail"
	);

	let mut Drift = Process::Graph_Of(&[Row.clone()]);

	Drift.Edges = Process::Edges::default();

	assert!(
		Drift.Validate(&Required).is_err(),
		"edges that disagree with the nodes must fail the graph gate"
	);
}

#[test]
fn Surface_Mapping_Families_RoundTrip() {
	assert!(
		Validate::Families().is_ok(),
		"closed families must be exhaustive and round-trip"
	);

	let Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	assert!(Mapping::Validate_Descriptor_Labels(&Row).is_ok());

	let Rows = Mapping::Surface::Rows();

	assert_eq!(
		Rows.len(),
		Pattern::Enum::ALL.len(),
		"one specialization row per closed pattern"
	);
}

fn Shape_Description(
	Name: &str,

	Kind: TypeShape::ShapeDescriptionKind::Enum,
) -> TypeShape::ShapeDescription {
	TypeShape::ShapeDescription {
		ID: format!("TypeShape:Surface::Self.{Name}"),

		Name: Name.to_string(),

		Module: String::from("Surface::Self"),

		Kind,

		Members: vec![TypeShape::ShapeDescriptionMember {
			Name: String::from("Field"),

			Kind: TypeShape::ShapeDescriptionKind::Enum::Field,

			Type: String::from("String"),

			Optional: false,
		}],

		Source: String::from(
			"Element/Common/Configuration/Source/Surface/Test.rs",
		),

		Provenance: String::from(
			"Maintain.DeriveTransport.Project.TypeShape@1",
		),
	}
}

fn Full_Catalog() -> TypeShape::DescriptionCatalog {
	let mut Rows: Vec<TypeShape::ShapeDescription> = Vec::new();

	for Core in TypeShape::CoreType::Enum::ALL {
		Rows.push(Shape_Description(
			Core.Symbols()[0],
			TypeShape::ShapeDescriptionKind::Enum::Struct,
		));
	}

	TypeShape::DescriptionCatalog::New(Rows)
}

fn Inventory_Row(ID: &str) -> Inventory::Row {
	Inventory::Row {
		ID: ID.to_string(),

		Plane: String::from("RendererMain"),

		Mechanism: String::from("registerChannel"),

		Key: String::from("localPty:createProcess"),

		Method: String::from("createProcess"),

		Signature: String::from("localPty:createProcess(options) -> id"),

		Owner: String::from("Mountain"),

		Provider: String::from("Native"),

		Source: String::from(
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/Terminal/LocalPTY/LocalPTYCreateProcess.rs",
		),

		Status: String::from("Derived"),

		Derivation: String::from("Fact.Surface.ChannelCall"),
	}
}

#[test]
fn Inventory_Projection_Derives_Containers_Descriptors_Facets_And_Graph() {
	let Rows = vec![Inventory_Row(
		"RendererMain/registerChannel/localPty:createProcess/createProcess",
	)];

	let Containers = Inventory::Rows(&Rows);

	assert_eq!(Containers.len(), 1);

	assert!(Containers[0].Validate().is_ok());

	assert!(
		Containers[0]
			.Facets
			.Get(crate::Notice::NoticeFacet::Enum::Compatibility)
			.is_some()
	);

	let Descriptors = Inventory::Descriptors(&Rows);

	assert_eq!(Descriptors.len(), 1);

	assert!(
		Descriptors[0].Validate().is_ok(),
		"projected SurfaceDescriptor row validates through the Kind hook"
	);

	assert!(Descriptors[0].NoticeID.starts_with("HostBoundaryIPC:"));

	let Facets = Inventory::Facet_Rows(&Rows);

	assert!(Facet::Rows(&Facets).is_ok());

	let Links = Inventory::Facet_Links(&Rows);

	assert!(Links.iter().all(|Each| {
		Each.Body.Relation == crate::Notice::RelationKind::Enum::Contains
	}));

	let Graph = Inventory::Graph(&Rows);

	assert!(Graph.Validate().is_ok());

	assert!(Graph.Is_Acyclic());

	assert!(Graph.Containers.len() > Graph.Links.len());
}

#[test]
fn Inventory_Projection_Refuses_Empty_Identity() {
	let Rows = vec![Inventory_Row("")];

	assert!(
		Rows[0].Validate().is_err(),
		"empty collector id must fail row validation"
	);

	assert!(
		Inventory::Rows(&Rows)[0].Validate().is_err(),
		"empty collector id must fail container validation"
	);

	assert!(
		Inventory::Descriptors(&Rows)[0].Body.Key.is_empty(),
		"descriptor carries the collector identity in its Key slot"
	);
}

#[test]
fn Borrowed_Notice_Rows_Validate_Project_And_Report() {
	let Closed_Row = Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	);

	let mut Disabled_Row = Closed(
		Kind::Enum::Provider,
		Pattern::Enum::ProviderRegistration,
		"language-provider",
		"register",
	);

	Disabled_Row.Implementation = State::Implementation::Enum::Disabled;

	Disabled_Row.State = State::Lifecycle::Enum::Declared;

	Disabled_Row.Verification = State::Verification::Enum::None;

	let Notices = vec![
		crate::Notice::SurfaceDescriptor::From_Body(
			Closed_Row.ID.clone(),
			Closed_Row.clone(),
		),
		crate::Notice::SurfaceDescriptor::From_Body(
			Disabled_Row.ID.clone(),
			Disabled_Row.clone(),
		),
	];

	assert!(
		Validate::Notice_Rows(&Notices).is_ok(),
		"canonical Notice rows validate through the descriptor hook"
	);

	assert!(
		Validate::Conform::Notice_Rows(&Notices).is_ok(),
		"canonical Notice rows conform without body clones"
	);

	let mut All = Project::Selector::default();

	All.Include_Disabled = true;

	assert_eq!(
		Project::Notice_Rows(&Notices, &All).expect("valid rows project").len(),
		2
	);

	let Default_Selector = Project::Selector::default();

	assert_eq!(
		Project::Notice_Rows(&Notices, &Default_Selector)
			.expect("valid rows project")
			.len(),
		1,
		"disabled rows are excluded unless requested"
	);

	let By_Notice = Report::SurfaceReportRow::Of_Notices(&Notices);

	let By_Body = Report::SurfaceReportRow::Of(&[Closed_Row, Disabled_Row]);

	assert_eq!(
		By_Notice, By_Body,
		"borrowed Notice rows and body rows produce the same report"
	);
}

#[test]
fn Gap_Graph_Edges_Flatten_Typed_Links() {
	let Rows = vec![Closed(
		Kind::Enum::MainThreadProtocol,
		Pattern::Enum::RequestResponse,
		"MainThreadThing",
		"doIt",
	)];

	let Graph =
		Gap::Graph::Build(&Rows).expect("valid rows build the closure graph");

	let Edges = Gap::Graph::Edges(&Graph);

	assert!(
		!Edges.is_empty(),
		"typed Link vectors flatten into relation triples"
	);

	assert!(Edges.iter().all(|Each| {
		!Each.0.is_empty() && !Each.1.is_empty() && !Each.2.is_empty()
	}));

	assert_eq!(
		Edges.len() as u64,
		Gap::Graph::Measure(&Graph).Edges.Value(),
		"flattened edges match the measured link count"
	);
}

use super::{
	Channel,
	Descriptor,
	Facet,
	Gap,
	Inventory,
	Kind,
	Mapping,
	Measurement,
	Operation,
	Pattern,
	Process,
	Project,
	Report,
	Runtime,
	State,
	TypeShape,
	TypeShape::TypeShapeKindOf,
	Validate,
};
