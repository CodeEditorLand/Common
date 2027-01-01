//! # Common::Test::TypeSystem::ContainerGraph_Derives_Members_And_Rejects_Cycles: graph laws contract
//!
//! ## Contract
//!
//! - Members/Children derive only from Contains (From == Parent) and PartOf (To
//!   == Parent) links; non-containment links never add members and repeated
//!   containment links deduplicate (L9 single graph source).
//! - `Is_Acyclic` rejects any Contains/PartOf cycle but allows cycles through
//!   non-containment relations (L4).
//! - `Validate` refuses duplicate resolved containers, empty link endpoints,
//!   links with missing endpoints, and cyclic containment (L2, L4).
//! - An empty graph is valid and acyclic; an empty Members parent refuses.

use Common::Notice::{
	ContainerGraph,
	ContainerRef,
	LinkRow,
	Members,
	RelationKind,
};

fn Resolved(ID: &str) -> ContainerRef {

	ContainerRef::Resolved(ID.to_string(), String::from("Kind"))
}

fn Link(From: &str, To: &str, Relation: RelationKind::Enum) -> LinkRow {

	LinkRow {
		From: From.to_string(),

		To: To.to_string(),

		Relation,

		Label: String::new(),
	}
}

#[test]
fn Fn() {

	let Empty = ContainerGraph::New();

	assert!(Empty.Is_Empty());

	assert_eq!(Empty.Len(), 0);

	assert!(Empty.Is_Acyclic());

	assert!(Empty.Validate().is_ok());

	let mut Graph = ContainerGraph {
		Containers: vec![
			Resolved("Container:A"),

			Resolved("Container:B"),

			Resolved("Container:C"),
		],

		Links: vec![
			Link("Container:A", "Container:B", RelationKind::Enum::Contains),

			Link("Container:C", "Container:A", RelationKind::Enum::PartOf),

			Link("Container:B", "Container:A", RelationKind::Enum::RefersTo),

			Link("Container:A", "Container:B", RelationKind::Enum::Contains),
		],
	};

	assert!(Graph.Is_Acyclic());

	assert!(Graph.Validate().is_ok());

	let Members = Graph.Members_Of("Container:A");

	assert_eq!(Members.Parent, "Container:A");

	assert_eq!(Members.Len(), 2);

	assert!(Members.Contains("Container:B"));

	assert!(Members.Contains("Container:C"));

	assert!(!Members.Contains("Container:A"));

	assert!(Members.Validate().is_ok());

	assert_eq!(Graph.Children_Of("Container:A"), Members);

	assert!(Graph.Members_Of("Container:B").Is_Empty());

	let mut Cyclic = Graph.clone();

	Cyclic.Links.push(Link(
		"Container:B",

		"Container:A",

		RelationKind::Enum::Contains,
	));

	assert!(!Cyclic.Is_Acyclic());

	assert!(Cyclic.Validate().is_err());

	let mut Self_Cycle = Graph.clone();

	Self_Cycle.Links.push(Link(
		"Container:A",

		"Container:A",

		RelationKind::Enum::Contains,
	));

	assert!(!Self_Cycle.Is_Acyclic());

	let mut Non_Containment_Cycle = Graph.clone();

	Non_Containment_Cycle.Links.push(Link(
		"Container:A",

		"Container:B",

		RelationKind::Enum::RefersTo,
	));

	assert!(Non_Containment_Cycle.Is_Acyclic());

	assert!(Non_Containment_Cycle.Validate().is_ok());

	let mut Duplicate = Graph.clone();

	Duplicate.Containers.push(Resolved("Container:A"));

	assert!(Duplicate.Validate().is_err());

	let mut Missing_Endpoint = Graph.clone();

	Missing_Endpoint.Links.push(Link(
		"Container:A",

		"Container:Missing",

		RelationKind::Enum::Contains,
	));

	assert!(Missing_Endpoint.Validate().is_err());

	let mut Empty_Endpoint = Graph.clone();

	Empty_Endpoint.Links.push(Link(
		"Container:A",

		"",

		RelationKind::Enum::Contains,
	));

	assert!(Empty_Endpoint.Validate().is_err());

	Graph.Links.push(Link(
		"Container:B",

		"Container:C",

		RelationKind::Enum::Contains,
	));

	assert!(Graph.Validate().is_ok());

	assert_eq!(Graph.Members_Of("Container:B").Len(), 1);

	assert!(Graph.Members_Of("Container:B").Contains("Container:C"));

	assert!(Members::Of("", &[]).Validate().is_err());

	assert!(Members::Of("Container:A", &[]).Is_Empty());
}
