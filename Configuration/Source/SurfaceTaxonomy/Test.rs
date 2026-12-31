//! # SurfaceTaxonomy::Test: exhaustiveness, graph and negative-control tests
//!
//! ## Contract
//!
//! - Families_Are_Exhaustive proves every closed family round-trips and every
//!   NodeKind/RelationKind/Pattern/SurfaceKind/TypeKind is covered.
//! - TypeShape_Samples_Normalize proves the TypeShape/TypeRef model classifies
//!   every closed TypeKind and declaration kind.
//! - Catalog_Maps_To_Closed_Dimensions proves one fact per category maps to
//!   closed NodeKind/RelationKind/Pattern/SurfaceKind values and the typed graph
//!   evaluates through the generic gate.
//! - Negative controls prove missing categories, duplicate facts, duplicate
//!   nodes, dangling edges, bad descriptor labels, wrong node kinds and
//!   incompatible overlays all fail.
//! - MUST stay pure: no file, store or build access.

use super::super::Surface::Graph::Kind as CoreKind;
use super::super::Surface::Graph::NodeKind;
use super::super::Surface::Graph::Transform as CoreTransform;
use super::super::Surface::Validate as CoreValidate;
use super::{Fact, Graph, Mapping, TypeShape, Validate};

fn Sample_Row() -> super::super::Surface::Descriptor::Struct {
	let Kind = super::super::Surface::Kind::Enum::MainThreadProtocol;

	let Shape = "MainThreadThing";

	let Member = "doIt";

	super::super::Surface::Descriptor::Struct {
		ID:CoreValidate::Key(Kind, Shape, Member),
		Kind,
		Pattern:super::super::Surface::Pattern::Enum::RequestResponse,
		Shape:Shape.to_string(),
		Member:Member.to_string(),
		TypeSignature:String::from("MainThreadThing.doIt(value: string): Thenable<void>"),
		Direction:String::from("ClientToHost"),
		Request:String::from("string"),
		Response:String::from("Thenable<void>"),
		Event:String::from("None"),
		Stream:String::from("None"),
		Handle:String::from("None"),
		Key:String::from("string"),
		Codec:String::from("Hosted::Boundary"),
		Owner:String::from("StockRenderer"),
		ReplyPolicy:String::from("AwaitRenderer"),
		EffectPolicy:String::from("None"),
		Guard:String::from("OwnerGate"),
		SessionScope:String::from("Session"),
		Capability:String::from("TierMainThread"),
		Tier:String::from("Stock"),
		Provenance:String::from("Maintain.Codegen.MainThreadProtocol"),
		Certificate:String::from("Land.SurfaceDescriptor/1"),
		Tests:String::from("Element/Common/Test/Surface.rs"),
		Family:String::from("MainThreadProtocol"),
		Source:String::from("Store::Derived::MainThreadProtocol"),
		State:super::super::Surface::State::Lifecycle::Enum::Described,
		Implementation:super::super::Surface::State::Implementation::Enum::Stock,
		Verification:super::super::Surface::State::Verification::Enum::Static,
		Weight:2,
		Tile:String::new(),
		Match:String::from("Exact"),
		Provider:String::from("DefaultProvider"),
		RowState:String::from("Descriptor"),
	}
}

fn Full_Catalog() -> Fact::ShapeCatalog {
	use super::super::Surface::Pattern::Enum as Pattern;

	let mut Catalog = Fact::ShapeCatalog::New();

	Catalog.Push(Fact::Extract::Declaration(
		"Shape",
		TypeShape::DeclarationKind::Enum::Interface,
		"export interface Shape { value: string }",
		"Store::Upstream::VSCodeDTS",
		"Rest.Inspect.Fact",
		1,
	));

	Catalog.Push(Fact::Extract::Protocol(
		"MainThreadThingShape",
		"MainThreadThing",
		vec![("$doIt", "$doIt(value: string): Thenable<void>", false, false)],
		"Store::Upstream::VSCodeProtocol",
		"Maintain.Codegen.MainThreadProtocol",
		2,
	));

	Catalog.Push(Fact::Extract::Command("workbench.action.test", "Store::Command", "Rest.Inspect.Fact", 1));

	Catalog.Push(Fact::Extract::Context_Key("editorFocus", "Store::Upstream::Contribution", "Rest.Inspect.Fact", 1));

	Catalog.Push(Fact::ShapeFact::Provider(Fact::ProviderFact {
		ID:String::from("Provider:language"),
		Name:String::from("language"),
		Pattern:Pattern::ProviderRegistration,
		Source:String::from("Common::Provider::Registration::Rows"),
		Provenance:String::from("Maintain.Codegen.Transport"),
		Weight:1,
	}));

	Catalog.Push(Fact::ShapeFact::Object(Fact::ObjectFact {
		ID:String::from("Object:status"),
		Name:String::from("status"),
		Handle:String::from("StatusItem"),
		Source:String::from("Common::ObjectOwnership::Table::Rows"),
		Provenance:String::from("Maintain.Codegen.Transport"),
		Weight:1,
	}));

	Catalog.Push(Fact::Extract::Contribution("menus", "editor/context", "Store::Upstream::Contribution", "Rest.Inspect.Fact", 1));

	Catalog.Push(Fact::ShapeFact::Wire(Fact::WireFact {
		ID:String::from("Wire:ipc:test"),
		Wire:String::from("ipc:test"),
		Channel:String::from("IPC/test"),
		Pattern:Pattern::RequestResponse,
		Source:String::from("Common::Transport::Manifest::Entry"),
		Provenance:String::from("Maintain.Codegen.Transport"),
		Weight:1,
	}));

	Catalog.Push(Fact::ShapeFact::Event(Fact::EventFact {
		ID:String::from("Event:onDidChange"),
		Name:String::from("onDidChange"),
		Payload:String::from("Event<string>"),
		Source:String::from("Store::Upstream::VSCodeDTS"),
		Provenance:String::from("Rest.Inspect.Fact"),
		Weight:1,
	}));

	Catalog.Push(Fact::ShapeFact::State(Fact::StateFact {
		ID:String::from("State:editor"),
		Name:String::from("editor"),
		Key:String::from("string"),
		Source:String::from("Store::Derived::Surface"),
		Provenance:String::from("Maintain.Codegen.Transport"),
		Weight:1,
	}));

	Catalog.Push(Fact::ShapeFact::Effect(Fact::EffectFact {
		ID:String::from("Effect:edit"),
		Name:String::from("edit"),
		Effect_Policy:String::from("EffectClaims"),
		Source:String::from("Store::Upstream::EffectClaim"),
		Provenance:String::from("Maintain.Codegen.Transport"),
		Weight:1,
	}));

	Catalog.Push(Fact::ShapeFact::Handle(Fact::HandleFact {
		ID:String::from("Handle:webview"),
		Name:String::from("webview"),
		Handle:String::from("WebviewPanel"),
		Source:String::from("Common::ObjectOwnership::Table::Rows"),
		Provenance:String::from("Maintain.Codegen.Transport"),
		Weight:1,
	}));

	Catalog.Push(Fact::ShapeFact::Derivation(Fact::DerivationFact {
		ID:String::from("Derivation:keys"),
		Name:String::from("keys"),
		Generator:String::from("Maintain.Derive.FactKeys"),
		Source:String::from("Store::Derived::FeatureGraph"),
		Provenance:String::from("Maintain.Derive.FactKeys"),
		Weight:1,
	}));

	Catalog.Push(Fact::Extract::Build_Profile("Full", "Mountain", "TierMainThread", "Store::Derived::FeatureGraph", "Maintain.FeatureCore", 1));

	Catalog.Push(Fact::Extract::Version("1.100.0", "sha256:test", "Store::Upstream::FactSnapshot", "Rest.Inspect.Fact", 1));

	Catalog.Push(Fact::ShapeFact::Surface(Sample_Row()));

	Catalog
}

#[test]
fn Families_Are_Exhaustive() {
	Validate::Families().expect("closed families must be exhaustive");
}

#[test]
fn TypeShape_Samples_Normalize() {
	for Sample in TypeShape::Samples() {
		let Actual = match Sample.Declaration {
			Some(Declaration) => TypeShape::Parse::Declaration("Sample", Declaration, Sample.Text).Kind(),

			None => TypeShape::Parse::Type_Ref(Sample.Text).Kind,
		};

		assert_eq!(Actual, Sample.Kind, "sample for {} normalized wrongly", Sample.Kind.As_Str());
	}

	assert_eq!(TypeShape::Parse::Type_Ref("string | number").Kind, TypeShape::TypeKind::Enum::Union);

	assert_eq!(TypeShape::Parse::Type_Ref("string & number").Kind, TypeShape::TypeKind::Enum::Intersection);

	assert_eq!(TypeShape::Parse::Type_Ref("Thenable<string>").Kind, TypeShape::TypeKind::Enum::Thenable);

	assert_eq!(TypeShape::Parse::Type_Ref("string[]").Kind, TypeShape::TypeKind::Enum::Array);

	assert_eq!(TypeShape::Parse::Type_Ref("string?").Kind, TypeShape::TypeKind::Enum::Optional);

	assert_eq!(TypeShape::Parse::Type_Ref("").Kind, TypeShape::TypeKind::Enum::Unknown);

	let Signature = TypeShape::Parse::Signature("doIt(value: string, rest?: CancellationToken): Thenable<void>");

	assert_eq!(Signature.Parameters.len(), 2);

	assert!(Signature.Parameters[1].Optional);

	assert_eq!(Signature.Return.Kind, TypeShape::TypeKind::Enum::Thenable);

	let Overloaded = TypeShape::Parse::Declaration(
		"doIt",
		TypeShape::DeclarationKind::Enum::Function,
		"export function doIt(value: string): void\nexport function doIt(value: number): void",
	);

	assert_eq!(Overloaded.Kind(), TypeShape::TypeKind::Enum::Overload);
}

#[test]
fn Catalog_Maps_To_Closed_Dimensions_And_Evaluates() {
	let Catalog = Full_Catalog();

	Validate::Catalog(&Catalog, Validate::Required_Shape_Categories()).expect("catalog validates");

	assert_eq!(Catalog.Len(), 16);

	let Mappings = Catalog.Mappings();

	assert_eq!(Mappings.len(), 16);

	for Mapping in &Mappings {
		assert!(!Mapping.Owner.is_empty());

		assert!(!Mapping.Measurement.is_empty());

		assert!(Mapping.Weight > 0);
	}

	let Graph = Graph::TypedGraph::From_Catalog(&Catalog);

	Graph.Validate().expect("typed graph validates");

	let Evaluation = Validate::Graph(&Graph, &Graph::TaxonomyGate).expect("typed graph evaluates");

	assert!(Evaluation.Nodes >= 16);

	assert!(Evaluation.Edges > 0);

	assert!(Evaluation.By_Kind.iter().any(|Each| Each.0 == "Type" && Each.1 >= 1));

	assert!(Evaluation.By_Kind.iter().any(|Each| Each.0 == "SurfaceBoundary" && Each.1 == 1));

	assert!(Evaluation.By_Kind.iter().any(|Each| Each.0 == "Policy" && Each.1 >= 1));
}

#[test]
fn Descriptor_Rows_Validate_And_Reject_Non_Closed_Labels() {
	let Row = Sample_Row();

	Validate::Descriptor(&Row).expect("sample descriptor validates");

	let mut Bad_Direction = Row.clone();

	Bad_Direction.Direction = String::from("Sideways");

	assert!(Validate::Descriptor(&Bad_Direction).is_err());

	let mut Bad_Reply = Row.clone();

	Bad_Reply.ReplyPolicy = String::from("Maybe");

	assert!(Validate::Descriptor(&Bad_Reply).is_err());

	let mut Bad_Owner = Row.clone();

	Bad_Owner.Owner = String::new();

	assert!(Validate::Descriptor(&Bad_Owner).is_err());

	let mut Bad_Scope = Row.clone();

	Bad_Scope.SessionScope = String::from("Forever");

	assert!(Validate::Descriptor(&Bad_Scope).is_err());

	let mut Bad_Guard = Row.clone();

	Bad_Guard.Guard = String::from("Magic");

	assert!(Validate::Descriptor(&Bad_Guard).is_err());

	let mut Bad_Tier = Row.clone();

	Bad_Tier.Tier = String::from("Mars");

	assert!(Validate::Descriptor(&Bad_Tier).is_err());
}

#[test]
fn Negative_Controls_Fail_Missing_Duplicates_And_Dangling() {
	let mut Incomplete = Fact::ShapeCatalog::New();

	Incomplete.Push(Fact::Extract::Command("workbench.action.test", "Store::Command", "Rest.Inspect.Fact", 1));

	assert!(
		Validate::Catalog(&Incomplete, Validate::Required_Shape_Categories()).is_err(),
		"catalog missing required categories must fail"
	);

	let mut Duplicate = Fact::ShapeCatalog::New();

	Duplicate.Push(Fact::Extract::Command("workbench.action.test", "Store::Command", "Rest.Inspect.Fact", 1));

	Duplicate.Push(Fact::Extract::Command("workbench.action.test", "Store::Command", "Rest.Inspect.Fact", 1));

	assert!(
		Validate::Catalog(&Duplicate, &[]).is_err(),
		"duplicate fact identities must fail"
	);

	let mut Duplicate_Nodes = Graph::TypedGraph::New();

	Duplicate_Nodes.Push_Node(Graph::TypedNode::Type(Graph::GraphNode::New(
		String::from("Type:Shape"),
		TypeShape::TypeShape::default(),
	)));

	Duplicate_Nodes.Push_Node(Graph::TypedNode::Type(Graph::GraphNode::New(
		String::from("Type:Shape"),
		TypeShape::TypeShape::default(),
	)));

	assert!(Duplicate_Nodes.Validate().is_err(), "duplicate node ids must fail");

	let mut Dangling = Graph::TypedGraph::New();

	Dangling.Push_Node(Graph::TypedNode::Type(Graph::GraphNode::New(
		String::from("Type:Shape"),
		TypeShape::TypeShape::default(),
	)));

	Dangling.Push_Edge(Graph::TypedEdge::Owns(Graph::ContractEdge::New(
		String::from("Type:Shape"),
		String::from("Owner/Missing"),
		String::from("Missing"),
	)));

	assert!(Dangling.Validate().is_err(), "dangling edge endpoints must fail");

	assert!(
		Validate::Catalog(&Fact::ShapeCatalog::New(), Validate::Required_Shape_Categories()).is_err(),
		"empty catalog must fail"
	);
}

#[test]
fn Schema_Instance_And_Operation_Delegate_To_Core_Node() {
	let Node = Graph::GraphNode::<Graph::TypeNode>::New(
		String::from("Type:Shape"),
		TypeShape::TypeShape::default(),
	);

	assert_eq!(Node.Kind, <Graph::TypeNode as CoreKind>::Kind);

	assert_eq!(Graph::Operation::Describe::<Graph::TypeNode>(&Node), "Type:Type:Shape");

	assert_eq!(Graph::Operation::Project::<Graph::TypeNode>(&Node), "Type.Type:Shape");

	Graph::Operation::Validate::<Graph::TypeNode>(&Node).expect("node validates");

	let mut Wrong = Graph::GraphNode::<Graph::TypeNode>::New(
		String::from("Type:Shape"),
		TypeShape::TypeShape::default(),
	);

	Wrong.Kind = NodeKind::Enum::Operation;

	assert!(
		Graph::Operation::Validate::<Graph::TypeNode>(&Wrong).is_err(),
		"schema kind mismatch must fail"
	);

	let Left = Graph::Graph::<Graph::TypeNode, super::super::Surface::Graph::Owns> {
		Nodes:vec![Node.clone()],
		Edges:Vec::new(),
	};

	let Right = Graph::Graph::<Graph::TypeNode, super::super::Surface::Graph::Owns> {
		Nodes:Vec::new(),
		Edges:Vec::new(),
	};

	let Composed = Graph::Operation::Compose::<Graph::TypeNode, super::super::Surface::Graph::Owns>(&Left, &Right);

	assert_eq!(Composed.Nodes.len(), 1);

	let Measured = Graph::Operation::Measure::<Graph::TypeNode, super::super::Surface::Graph::Owns>(&Composed);

	assert_eq!(Measured.Nodes, 1);

	let _Instance:Graph::Instance<Graph::TypeNode> = Graph::Instance::<Graph::TypeNode>::With_Policy(
		String::from("Type:Shape"),
		TypeShape::TypeShape::default(),
		super::super::Surface::Schema::Policy::Struct {
			Reply:String::new(),
			Effect:String::new(),
			Guard:String::new(),
			Scope:String::new(),
			Capability:String::new(),
			Tier:String::new(),
		},
		super::super::Surface::Schema::Provenance::Struct {
			Generator:String::new(),
			Upstream_Version:String::new(),
			Upstream_Digest:String::new(),
			Certificate:String::new(),
		},
	);

	let _Specialization:Graph::Specialization<Graph::TypeNode> = Graph::Instance::<Graph::TypeNode>::With_Policy(
		String::from("Type:Shape"),
		TypeShape::TypeShape::default(),
		super::super::Surface::Schema::Policy::Struct {
			Reply:String::new(),
			Effect:String::new(),
			Guard:String::new(),
			Scope:String::new(),
			Capability:String::new(),
			Tier:String::new(),
		},
		super::super::Surface::Schema::Provenance::Struct {
			Generator:String::new(),
			Upstream_Version:String::new(),
			Upstream_Digest:String::new(),
			Certificate:String::new(),
		},
	);
}

#[test]
fn Descriptor_Transform_Encode_Decode_Route_Execute_Project_Migrate() {
	let Transform = Graph::DescriptorTransform;

	let Row = Sample_Row();

	let Text = Transform.Encode(&Row).expect("encode");

	let Decoded = Transform.Decode(&Text).expect("decode");

	assert_eq!(Decoded, Row.ID);

	assert_eq!(Transform.Route(&Row.ID), Some(String::from("MainThreadProtocol")));

	assert_eq!(Transform.Execute(Row.clone()).expect("execute"), Row.ID);

	assert_eq!(Transform.Project(), "SurfaceDescriptor");

	assert!(Transform.Migrate("1.100.0", "1.101.0").is_ok());

	assert!(Transform.Migrate("", "1.101.0").is_err());

	let mut Invalid = Row.clone();

	Invalid.Direction = String::from("Sideways");

	assert!(Transform.Execute(Invalid).is_err());
}

#[test]
fn Version_Overlay_Detects_Added_Removed_And_Changed() {
	let mut Old = Fact::ShapeCatalog::New();

	Old.Push(Fact::Extract::Command("workbench.action.keep", "Store::Command", "Rest.Inspect.Fact", 1));

	let mut New = Fact::ShapeCatalog::New();

	New.Push(Fact::Extract::Command("workbench.action.keep", "Store::Command", "Rest.Inspect.Fact", 1));

	New.Push(Fact::Extract::Command("workbench.action.added", "Store::Command", "Rest.Inspect.Fact", 1));

	let Diff = Fact::Diff(&Old, &New);

	assert_eq!(Diff.Added, vec![String::from("Command:workbench.action.added")]);

	assert!(Diff.Removed.is_empty());

	assert!(Diff.Changed.is_empty());

	let Forward = Fact::Overlay(&Old, &New, "1.100.0", "1.101.0");

	assert!(Forward.Compatible);

	Validate::Version_Overlay(&Old, &New, &Forward).expect("forward overlay validates");

	let Backward = Fact::Overlay(&New, &Old, "1.101.0", "1.100.0");

	assert!(!Backward.Compatible);

	assert_eq!(Backward.Removed, vec![String::from("Command:workbench.action.added")]);

	Validate::Version_Overlay(&New, &Old, &Backward).expect("backward overlay validates");

	let mut Tampered = Forward.clone();

	Tampered.Removed.push(String::from("Command:workbench.action.keep"));

	assert!(
		Validate::Version_Overlay(&Old, &New, &Tampered).is_err(),
		"tampered overlay must fail"
	);
}

#[test]
fn Notice_Aliases_Cover_Taxonomy_Rows() {
	let Row = Sample_Row();

	let Surface = super::super::Notice::SurfaceDescriptor::From_Body(Row.ID.clone(), Row.clone());

	assert!(Surface.Validate().is_ok());

	assert_eq!(Surface.Project().ID, Row.ID);

	assert!(Surface.Describe().contains("SurfaceDescriptor:"));

	let Shape = super::super::Notice::TypeShape::From_Body(
		String::from("TypeShape:Shape"),
		super::super::Surface::Schema::TypeShape::Struct::default(),
	);

	assert!(Shape.Validate().is_ok());

	let Catalog = super::NoticeCatalog::New();

	assert!(Catalog.Is_Empty());

	let _Gate:super::NoticeGate = Graph::TaxonomyGate;

	let _Shape:super::NoticeTypeShapeRow = TypeShape::TypeShape::default();
}

#[test]
fn Channel_Taxonomy_Families_And_Descriptor_Projection() {
	super::Channel::Families().expect("channel families must be exhaustive");

	let Row = Sample_Row();

	let Channel = super::Channel::From_Descriptor_Row(&Row);

	super::Channel::Validate(&Channel).expect("derived channel validates");

	assert_eq!(Channel.ChannelId, Row.ID);

	assert_eq!(Channel.ChannelKind, super::Channel::Classify(&Row));

	let mut Bad = Channel.clone();

	Bad.Direction = String::from("Sideways");

	assert!(super::Channel::Validate(&Bad).is_err(), "non-closed channel direction must fail");

	let mut Bad_Scope = Channel.clone();

	Bad_Scope.Scope = String::from("Forever");

	assert!(super::Channel::Validate(&Bad_Scope).is_err(), "non-closed channel scope must fail");

	let Rows = super::Channel::Rows_From_Descriptors(&[Row]);

	assert_eq!(Rows.len(), 1);
}

#[test]
fn Notice_Facets_Families_And_Descriptor_Projection() {
	super::Facets::Families().expect("notice facet family must be exhaustive");

	let Row = Sample_Row();

	let Facets = super::Facets::From_Descriptor_Row(&Row);

	assert_eq!(Facets.len(), 25);

	super::Facets::Rows(&Facets).expect("facet rows validate");

	let Links = super::Facets::Links(&Facets);

	assert_eq!(Links.len(), 25);

	let PartOf = super::Facets::PartOf_Links(&Facets);

	assert_eq!(PartOf.len(), 25);

	assert_eq!(PartOf[0].2, super::super::Surface::Graph::RelationKind::Enum::PartOf);

	assert_eq!(Links[0].0, Row.ID);

	let mut Bad = Facets[0].clone();

	Bad.Value = String::new();

	assert!(super::Facets::Validate(&Bad).is_err(), "empty facet value must fail");

	let mut Duplicate = Facets.clone();

	Duplicate.push(Facets[0].clone());

	assert!(super::Facets::Rows(&Duplicate).is_err(), "duplicate facet id must fail");
}