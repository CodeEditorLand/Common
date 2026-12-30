use super::{Descriptor, Kind, Measurement, Pattern, Runtime, State, Validate};

fn Sample(Kind:Kind::Enum, Pattern:Pattern::Enum, Shape:&str, Member:&str) -> Descriptor::Struct {
	Descriptor::Struct {
		ID:Validate::Key(Kind, Shape, Member),
		Kind,
		Pattern,
		Shape:Shape.to_string(),
		Member:Member.to_string(),
		TypeSignature:format!("{Member}(): string"),
		Direction:"ClientToHost".to_string(),
		Request:"string".to_string(),
		Response:"string".to_string(),
		Event:"None".to_string(),
		Stream:"None".to_string(),
		Handle:"None".to_string(),
		Key:"string".to_string(),
		Codec:match Pattern {
			Pattern::Enum::LocalOnly => "None".to_string(),
			_ => "Hosted::Boundary".to_string(),
		},
		Owner:"StockRenderer".to_string(),
		ReplyPolicy:match Pattern {
			Pattern::Enum::LocalOnly => "None".to_string(),
			_ => "AwaitRenderer".to_string(),
		},
		EffectPolicy:"None".to_string(),
		Guard:"OwnerGate".to_string(),
		SessionScope:"Session".to_string(),
		Capability:"TierMainThread".to_string(),
		Tier:"Stock".to_string(),
		Provenance:"Test".to_string(),
		Certificate:"Test".to_string(),
		Tests:"Surface::Test".to_string(),
		Family:"sample".to_string(),
		Source:"Test".to_string(),
		State:State::Lifecycle::Enum::Described,
		Implementation:State::Implementation::Enum::Stock,
		Verification:State::Verification::Enum::Static,
		Weight:1,
	}
}

#[test]
fn Descriptor_Validation_Refuses_Missing_Owner_And_Duplicate_Key() {
	let mut Row = Sample(Kind::Enum::MainThreadProtocol, Pattern::Enum::RequestResponse, "MainThreadThing", "doIt");

	Validate::Descriptor(&Row).expect("sample validates");

	Row.Owner = String::new();

	assert!(Validate::Descriptor(&Row).is_err());

	let First = Sample(Kind::Enum::MainThreadProtocol, Pattern::Enum::RequestResponse, "MainThreadThing", "doIt");

	assert!(Validate::Rows(&[First.clone(), First]).is_err());
}

#[test]
fn Local_Only_Surface_Has_No_Transport_Codec() {
	let Row = Sample(Kind::Enum::UserInterfaceLocalOnly, Pattern::Enum::LocalOnly, "editor", "open");

	Validate::Descriptor(&Row).expect("local-only validates");

	let mut Wrong = Row.clone();

	Wrong.Codec = "Hosted::Boundary".to_string();

	assert!(Validate::Descriptor(&Wrong).is_err());
}

#[test]
fn Measurement_Counts_By_Kind_And_Keeps_Disabled_Separate() {
	let mut Disabled = Sample(Kind::Enum::Provider, Pattern::Enum::ProviderRegistration, "language-provider", "register");

	Disabled.Implementation = State::Implementation::Enum::Disabled;

	Disabled.State = State::Lifecycle::Enum::Declared;

	Disabled.Verification = State::Verification::Enum::None;

	let Rows = vec![
		Sample(Kind::Enum::MainThreadProtocol, Pattern::Enum::RequestResponse, "MainThreadThing", "doIt"),
		Disabled,
	];

	let Measured = Measurement::Struct::Count(&Rows);

	assert_eq!(Measured.Total, 2);

	assert_eq!(Measured.Disabled, 1);

	assert_eq!(Measured.Missing_Or_Stub, 0);

	assert_eq!(Measured.ByKind.get("MainThreadProtocol").copied(), Some(1));

	assert_eq!(Measured.ByKind.get("Provider").copied(), Some(1));
}

#[test]
fn Bridge_Is_The_Communication_Specialization_Of_Surface() {
	let Row = Sample(Kind::Enum::HostBoundaryIPC, Pattern::Enum::RequestResponse, "IPC/commands", "execute");

	let Bridge = Runtime::Bridge::<Pattern::RequestResponse>::New(Row, "TauriIPC".to_string());

	assert_eq!(Bridge.Surface().Describe().Owner, "StockRenderer");

	assert!(Bridge.Surface().Route().is_some());

	Bridge.Close();
}
#[test]
fn Schema_Node_Contract_Validates_Describes_Projects_And_Rejects_Empty_Id() {
	use super::Schema::{Contract, Node, SurfaceSchema};

	let Row = Sample(Kind::Enum::MainThreadProtocol, Pattern::Enum::RequestResponse, "MainThreadThing", "doIt");

	let Node = Node::<SurfaceSchema>::New(Row.ID.clone(), Row.clone());

	assert_eq!(Node.Kind, super::Graph::NodeKind::Enum::SurfaceBoundary);

	assert!(Contract::Validate(&Node).is_ok());

	assert!(Contract::Describe(&Node).contains("SurfaceDescriptor:"));

	assert!(Contract::Transform(&Node).is_ok());

	assert!(Contract::Verify(&Node).is_ok());

	assert_eq!(Contract::Measure(&Node).Nodes, 1);

	assert_eq!(Contract::Project(&Node).ID, Row.ID);

	let Empty = Node::<SurfaceSchema>::New(String::new(), Row);

	assert!(Contract::Validate(&Empty).is_err());
}
