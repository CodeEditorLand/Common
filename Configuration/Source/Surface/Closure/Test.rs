use super::{Conform, Describe, Operation, Plan, Project, Report};
use super::super::{Pattern, Runtime, State, SurfaceDescriptor, SurfaceKind};

fn Gap_Row(Kind: SurfaceKind, Shape: &str, Member: &str, Owner: &str) -> SurfaceDescriptor {
	Describe::Row::<Pattern::RequestResponse>(Describe::Seed::New(
		Kind,
		Shape,
		Member,
		&format!("{Member}(): string"),
		Owner,
		"sample",
		"Target/Knowledge.redb#Upstream.VSCodeProtocol",
		"Maintain.Codegen.SurfaceDescriptor",
		10,
	))
	.expect("gap row describes")
}

#[test]
fn Describe_Gap_Defaults_To_Declared_Missing_None() {
	let Row = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadThing", "doIt", "Mountain");

	assert_eq!(Row.Pattern, Pattern::Enum::RequestResponse);

	assert_eq!(Row.ID, "MainThreadProtocol:MainThreadThing.doIt");

	assert_eq!(Row.State, State::Lifecycle::Enum::Declared);

	assert_eq!(Row.Implementation, State::Implementation::Enum::Missing);

	assert_eq!(Row.Verification, State::Verification::Enum::None);

	assert_eq!(Row.Codec, "Hosted::Boundary");

	assert_eq!(Row.ReplyPolicy, "Reply");

	assert_eq!(Row.Guard, "OwnerGate");

	assert_eq!(Row.SessionScope, "Session");

	assert_eq!(Row.Direction, "ClientToHost");

	assert_eq!(Row.Tests, "Pending");

	assert_eq!(Row.Certificate, "Pending");

	assert!(Conform::Descriptor(&Row).is_ok());
}

#[test]
fn Describe_Local_Only_Has_No_Transport_Codec() {
	let Row = Describe::Row::<Pattern::LocalOnly>(Describe::Seed::New(
		SurfaceKind::UserInterfaceLocalOnly,
		"editor",
		"open",
		"open(): void",
		"StockRenderer",
		"editor",
		"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",
		"Maintain.Codegen.SurfaceDescriptor",
		5,
	))
	.expect("local-only gap describes");

	assert_eq!(Row.Codec, "None");

	assert_eq!(Row.ReplyPolicy, "None");

	assert_eq!(Row.Direction, "Local");

	assert_eq!(Row.SessionScope, "Stateless");

	assert_eq!(Row.Pattern, Pattern::Enum::LocalOnly);

	assert!(Conform::Descriptor(&Row).is_ok());
}

#[test]
fn Plan_Orders_Steps_And_Classifies_Gap_Kind() {
	let mut Row = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadThing", "doIt", "Mountain");

	assert_eq!(Plan::Classify(&Row), Some(Plan::GapKind::Unowned));

	assert_eq!(
		Plan::Steps(&Row),
		vec![Plan::Step::Describe, Plan::Step::Own, Plan::Step::Implement, Plan::Step::Reach, Plan::Step::Verify]
	);

	Row.State = State::Lifecycle::Enum::Owned;

	assert_eq!(Plan::Classify(&Row), Some(Plan::GapKind::Unimplemented));

	assert_eq!(Plan::Steps(&Row), vec![Plan::Step::Implement, Plan::Step::Reach, Plan::Step::Verify]);

	Row.Implementation = State::Implementation::Enum::Stub;

	assert_eq!(Plan::Classify(&Row), Some(Plan::GapKind::Stub));

	Row.Implementation = State::Implementation::Enum::FallbackOnly;

	Row.State = State::Lifecycle::Enum::Implemented;

	assert_eq!(Plan::Classify(&Row), Some(Plan::GapKind::FallbackOnly));

	assert_eq!(Plan::Steps(&Row), vec![Plan::Step::Implement, Plan::Step::Reach, Plan::Step::Verify]);

	Row.Implementation = State::Implementation::Enum::Native;

	assert_eq!(Plan::Classify(&Row), Some(Plan::GapKind::Unreachable));

	assert_eq!(Plan::Steps(&Row), vec![Plan::Step::Reach, Plan::Step::Verify]);

	Row.State = State::Lifecycle::Enum::Reachable;

	assert_eq!(Plan::Classify(&Row), Some(Plan::GapKind::Unverified));

	assert_eq!(Plan::Steps(&Row), vec![Plan::Step::Verify]);

	Row.Verification = State::Verification::Enum::Static;

	Row.State = State::Lifecycle::Enum::Verified;

	assert_eq!(Plan::Classify(&Row), None);

	assert!(Plan::Steps(&Row).is_empty());
}

#[test]
fn Plan_Treats_Verified_And_Disabled_As_Not_Gaps() {
	let mut Verified = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadThing", "doIt", "Mountain");

	Verified.State = State::Lifecycle::Enum::Verified;

	Verified.Implementation = State::Implementation::Enum::Native;

	Verified.Verification = State::Verification::Enum::Static;

	assert!(Plan::Of(&Verified).is_none());

	assert!(!Plan::Is_Gap(&Verified));

	let mut Disabled = Gap_Row(SurfaceKind::Provider, "language-provider", "register", "Mountain");

	Disabled.Implementation = State::Implementation::Enum::Disabled;

	assert!(Plan::Is_Disabled(&Disabled));

	assert!(Plan::Of(&Disabled).is_none());

	assert!(!Plan::Is_Gap(&Disabled));

	assert!(Plan::Collect(&[Verified, Disabled]).is_empty());
}

#[test]
fn Conform_Refuses_Hand_Defined_Source_And_Duplicate_Key() {
	let mut Row = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadThing", "doIt", "Mountain");

	assert!(Conform::Descriptor(&Row).is_ok());

	Row.Source = "Hand".to_string();

	assert!(Conform::Descriptor(&Row).is_err());

	Row.Source = "Target/Knowledge.redb#Upstream.VSCodeProtocol".to_string();

	Row.Tests = "None".to_string();

	assert!(Conform::Descriptor(&Row).is_err());

	let Good = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadThing", "doIt", "Mountain");

	assert!(Conform::Rows(&[Good.clone(), Good]).is_err());
}

#[test]
fn Conform_Refuses_Verified_Row_With_Pending_Anchors() {
	let mut Row = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadThing", "doIt", "Mountain");

	Row.State = State::Lifecycle::Enum::Verified;

	Row.Implementation = State::Implementation::Enum::Native;

	Row.Verification = State::Verification::Enum::Static;

	assert!(Conform::Descriptor(&Row).is_err());

	Row.Tests = "Surface::Closure::Test".to_string();

	Row.Certificate = "Land.Certificate/1".to_string();

	assert!(Conform::Descriptor(&Row).is_ok());
}

#[test]
fn Conform_Refuses_Disabled_Row_With_Verification() {
	let mut Row = Gap_Row(SurfaceKind::Provider, "language-provider", "register", "Mountain");

	Row.Implementation = State::Implementation::Enum::Disabled;

	assert!(Conform::Descriptor(&Row).is_ok());

	Row.Verification = State::Verification::Enum::Static;

	assert!(Conform::Descriptor(&Row).is_err());
}

#[test]
fn Operation_Refuses_Disabled_And_Unimplemented_Execution() {
	let Gap = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadThing", "doIt", "Mountain");

	let Gap_Surface = Runtime::Surface::<Pattern::RequestResponse>::New(Gap.clone());

	assert_eq!(Operation::Describe(&Gap_Surface).ID, "MainThreadProtocol:MainThreadThing.doIt");

	assert!(Operation::Validate(&Gap_Surface).is_ok());

	assert_eq!(
		Operation::Route(&Gap_Surface).expect("route"),
		"MainThreadProtocol/MainThreadThing"
	);

	assert!(Operation::Execute(&Gap_Surface, "request".to_string(), |_Surface, Request| Ok(Request)).is_err());

	assert!(Operation::Verify(&Gap_Surface).is_err());

	let mut Disabled = Gap;

	Disabled.Implementation = State::Implementation::Enum::Disabled;

	let Disabled_Surface = Runtime::Surface::<Pattern::RequestResponse>::New(Disabled);

	assert!(Operation::Route(&Disabled_Surface).is_err());

	assert!(Operation::Execute(&Disabled_Surface, "request".to_string(), |_Surface, Request| Ok(Request)).is_err());
}

#[test]
fn Operation_Routes_Executes_Verifies_And_Projects_Ready_Surface() {
	let mut Row = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadThing", "doIt", "Mountain");

	Row.State = State::Lifecycle::Enum::Reachable;

	Row.Implementation = State::Implementation::Enum::Native;

	Row.Verification = State::Verification::Enum::Static;

	let Ready = Runtime::Surface::<Pattern::RequestResponse>::New(Row);

	assert_eq!(
		Operation::Execute(&Ready, "ping".to_string(), |_Surface, Request| Ok(format!("echo:{Request}")))
			.expect("execute"),
		"echo:ping"
	);

	assert!(Operation::Verify(&Ready).is_err());

	let mut Verified = Ready.Project();

	Verified.State = State::Lifecycle::Enum::Verified;

	Verified.Tests = "Surface::Closure::Test".to_string();

	Verified.Certificate = "Land.Certificate/1".to_string();

	let Verified_Surface = Runtime::Surface::<Pattern::RequestResponse>::New(Verified);

	assert!(Operation::Verify(&Verified_Surface).is_ok());

	assert_eq!(Operation::Project(&Verified_Surface).Owner, "Mountain");
}

#[test]
fn Report_Separates_Closed_Disabled_And_Open_Gaps() {
	let mut Closed = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadThing", "doIt", "Mountain");

	Closed.State = State::Lifecycle::Enum::Verified;

	Closed.Implementation = State::Implementation::Enum::Native;

	Closed.Verification = State::Verification::Enum::Static;

	Closed.Tests = "Surface::Closure::Test".to_string();

	Closed.Certificate = "Land.Certificate/1".to_string();

	let mut Disabled = Gap_Row(SurfaceKind::Provider, "language-provider", "register", "Mountain");

	Disabled.Implementation = State::Implementation::Enum::Disabled;

	let Open = Gap_Row(SurfaceKind::Provider, "language-provider", "resolve", "Mountain");

	let Rows = vec![Closed, Disabled, Open];

	assert!(Conform::Rows(&Rows).is_ok());

	let Measured = Report::Struct::Of(&Rows);

	assert_eq!(Measured.Total, 3);

	assert_eq!(Measured.Closed, 1);

	assert_eq!(Measured.Disabled, 1);

	assert_eq!(Measured.Gaps, 1);

	assert_eq!(Measured.ByGapKind.get("Unowned").copied(), Some(1));

	assert_eq!(Measured.ByOwner.get("Mountain").copied(), Some(1));

	assert_eq!(Measured.ByPattern.get("RequestResponse").copied(), Some(1));

	assert!((Measured.Closure_Percent() - 33.333_333).abs() < 0.01);

	assert!((Measured.Support_Score - 10.0).abs() < 0.001);

	assert!(Measured.Summary().contains("gaps=1"));
}

#[test]
fn Project_Filters_By_Selector_And_Sorts_By_Address() {
	let Zeta = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadZeta", "b", "Mountain");

	let Alpha = Gap_Row(SurfaceKind::MainThreadProtocol, "MainThreadAlpha", "a", "StockRenderer");

	let mut Disabled = Gap_Row(SurfaceKind::Provider, "language-provider", "register", "Mountain");

	Disabled.Implementation = State::Implementation::Enum::Disabled;

	let Rows = vec![Zeta, Alpha, Disabled];

	let Mountain = Project::Selector { Owner: Some("Mountain".to_string()), ..Project::Selector::default() };

	let Filtered = Project::Rows(&Rows, &Mountain).expect("project mountain");

	assert_eq!(Filtered.len(), 1);

	assert_eq!(Filtered[0].ID, "MainThreadProtocol:MainThreadZeta.b");

	let All = Project::Rows(&Rows, &Project::Selector::default()).expect("project all");

	assert_eq!(All.len(), 2);

	assert_eq!(All[0].ID, "MainThreadProtocol:MainThreadAlpha.a");

	assert_eq!(All[1].ID, "MainThreadProtocol:MainThreadZeta.b");

	let With_Disabled = Project::Selector { Include_Disabled: true, ..Project::Selector::default() };

	let Full = Project::Rows(&Rows, &With_Disabled).expect("project disabled");

	assert_eq!(Full.len(), 3);
}

