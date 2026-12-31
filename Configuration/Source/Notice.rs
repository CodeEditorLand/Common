//! # Common::Notice: the SINGLE singular generic struct primitive
//!
//! ## Contract
//! - `Notice<Subject: Kind, Body, Authority, Rule, Origin, Measure, Context, Link, Ability, View, Store, Layout, Wire, Shape>` is the one generic struct; `Kind` carries the associated Body/Authority/Rule/Origin/Measure/Context/Link/Ability/View/Store/Layout/Wire/Shape types and `Name`.
//! - Every concrete type is an alias: SurfaceDescriptor = Notice<SurfaceKind>, TypeShape = Notice<TypeShapeKind>, Gap = Notice<GapKind>, Handler = Notice<HandlerKind>, Effect<Action,Result> = Notice<EffectKind<Action,Result>>, Provider, State, ObjectHandle, Command, WebviewMessage, ExternalProtocol, Derivation, Local, Process, Composition, Knowledge, Buffer, Catalog, Graph, Edge<R> = Notice<RelationKind<R>>.
//! - `Describe`, `Validate`, `Transform`, `Verify`, `Measure`, `Project` are the generic operations; no parallel primitive exists.
//! - Supporting marker types: NoticeId, NoticeKey, NoticeKind, NoticePattern, NoticeState, NoticePolicy, NoticeAuthority, NoticeOrigin, NoticeMeasure, NoticeContext, NoticeLink, NoticeAbility, NoticeView, NoticeStore, NoticeLayout, NoticeWire, NoticeShape, NoticeSubject, NoticeBody, NoticeRow.
//! ## Limits
//! - Core primitive only; consumer/projection/validator migration is task-182; old Common::Surface names remain compatibility aliases until migrated.

/// Notice status taxonomy.
pub mod NoticeStatus {
	/// Status of one notice.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Declared, Described, Owned, Implemented, Reachable, Verified, Disabled, Missing, Stub, FallbackOnly }
	impl Default for Enum { fn default() -> Self { Enum::Declared } }
	impl Enum {
		/// Every status in lifecycle order.
		pub const ALL:&[Enum] = &[Enum::Declared, Enum::Described, Enum::Owned, Enum::Implemented, Enum::Reachable, Enum::Verified, Enum::Disabled, Enum::Missing, Enum::Stub, Enum::FallbackOnly];
		/// Canonical status label.
		pub const fn As_Str(self) -> &'static str { match self { Enum::Declared => "Declared", Enum::Described => "Described", Enum::Owned => "Owned", Enum::Implemented => "Implemented", Enum::Reachable => "Reachable", Enum::Verified => "Verified", Enum::Disabled => "Disabled", Enum::Missing => "Missing", Enum::Stub => "Stub", Enum::FallbackOnly => "FallbackOnly" } }
		/// Parses the canonical status label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
}
/// Stable notice identity.
pub type NoticeId = String;
/// Stable notice key.
pub type NoticeKey = String;
/// Notice kind label.
pub type NoticeKind = String;
/// Notice pattern label.
pub type NoticePattern = String;
/// Notice state label.
pub type NoticeState = String;
/// Notice policy label/row.
pub type NoticePolicy = crate::Surface::Schema::Policy::Struct;
/// Notice authority label.
pub type NoticeAuthority = String;
/// Notice origin/provenance label/row.
pub type NoticeOrigin = crate::Surface::Schema::Provenance::Struct;
/// Notice measure label.
pub type NoticeMeasure = String;
/// Notice context label.
pub type NoticeContext = String;
/// Notice link/relation label.
pub type NoticeLink = String;
/// Notice ability/capability label.
pub type NoticeAbility = String;
/// Notice view label.
pub type NoticeView = String;
/// Notice store label.
pub type NoticeStore = String;
/// Notice layout label.
pub type NoticeLayout = String;
/// Notice wire/codec label.
pub type NoticeWire = String;
/// Notice shape label.
pub type NoticeShape = String;
/// Notice subject kind parameter.
pub trait NoticeSubject {}
/// Notice body row alias.
pub type NoticeBody = crate::Surface::Descriptor::Struct;
/// Notice row alias (same as NoticeBody).
pub type NoticeRow = crate::Surface::Descriptor::Struct;

/// The one Kind trait carrying every associated generic of Notice.
pub trait Kind:'static {
	type Body;
	type Status;
	type Authority;
	type Rule;
	type Origin;
	type Measure;
	type Context;
	type Link;
	type Ability;
	type View;
	type Store;
	type Layout;
	type Wire;
	type Shape;
	const Name:&'static str;
	fn Columns() -> &'static [&'static str] { &[] }
	fn Validate(_Body:&Self::Body) -> Result<(), String> { Ok(()) }
}

/// The SINGLE singular generic struct Notice.
pub struct Notice<Subject:Kind, Body = <Subject as Kind>::Body, Status = <Subject as Kind>::Status, Authority = <Subject as Kind>::Authority, Rule = <Subject as Kind>::Rule, Origin = <Subject as Kind>::Origin, Measure = <Subject as Kind>::Measure, Context = <Subject as Kind>::Context, Link = <Subject as Kind>::Link, Ability = <Subject as Kind>::Ability, View = <Subject as Kind>::View, Store = <Subject as Kind>::Store, Layout = <Subject as Kind>::Layout, Wire = <Subject as Kind>::Wire, Shape = <Subject as Kind>::Shape> {
	/// Stable notice identity.
	pub NoticeId:String,
	/// Typed body row.
	pub Body:Body,
	/// Typed status.
	pub Status:Status,
	/// Typed authority.
	pub Authority:Authority,
	/// Typed rule/policy.
	pub Rule:Rule,
	/// Typed origin/provenance.
	pub Origin:Origin,
	/// Typed measure.
	pub Measure:Measure,
	/// Typed context.
	pub Context:Context,
	/// Typed link/relation.
	pub Link:Link,
	/// Typed ability/capability.
	pub Ability:Ability,
	/// Typed view.
	pub View:View,
	/// Typed store.
	pub Store:Store,
	/// Typed layout.
	pub Layout:Layout,
	/// Typed wire/codec.
	pub Wire:Wire,
	/// Typed shape.
	pub Shape:Shape,
	Marker:std::marker::PhantomData<fn() -> Subject>,
}

impl<Subject:Kind, Body, Status, Authority, Rule, Origin, Measure, Context, Link, Ability, View, Store, Layout, Wire, Shape> Notice<Subject, Body, Status, Authority, Rule, Origin, Measure, Context, Link, Ability, View, Store, Layout, Wire, Shape> {
	/// Builds one notice with explicit fields.
	#[allow(clippy::too_many_arguments)]
	pub fn New(NoticeId:String, Body:Body, Status:Status, Authority:Authority, Rule:Rule, Origin:Origin, Measure:Measure, Context:Context, Link:Link, Ability:Ability, View:View, Store:Store, Layout:Layout, Wire:Wire, Shape:Shape) -> Self {
		Self { NoticeId, Body, Status, Authority, Rule, Origin, Measure, Context, Link, Ability, View, Store, Layout, Wire, Shape, Marker:std::marker::PhantomData }
	}
	/// Describe the notice.
	pub fn Describe(&self) -> String where Subject:Kind, Body:std::fmt::Debug { format!("{}:{}", Subject::Name, self.NoticeId) }
}

impl<Subject:Kind> Notice<Subject, Subject::Body, Subject::Status, Subject::Authority, Subject::Rule, Subject::Origin, Subject::Measure, Subject::Context, Subject::Link, Subject::Ability, Subject::View, Subject::Store, Subject::Layout, Subject::Wire, Subject::Shape>
where
	Subject::Body:Clone,
	Subject::Status:Default,
	Subject::Authority:Default,
	Subject::Rule:Default,
	Subject::Origin:Default,
	Subject::Measure:Default,
	Subject::Context:Default,
	Subject::Link:Default,
	Subject::Ability:Default,
	Subject::View:Default,
	Subject::Store:Default,
	Subject::Layout:Default,
	Subject::Wire:Default,
	Subject::Shape:Default,
{
	/// Builds one notice from identity and body with default authority/rule/origin/measure/context/link/ability/view/store/layout/wire/shape.
	pub fn From_Body(NoticeId:String, Body:Subject::Body) -> Self {
		Self { NoticeId, Body, Status:Subject::Status::default(), Authority:Subject::Authority::default(), Rule:Subject::Rule::default(), Origin:Subject::Origin::default(), Measure:Subject::Measure::default(), Context:Subject::Context::default(), Link:Subject::Link::default(), Ability:Subject::Ability::default(), View:Subject::View::default(), Store:Subject::Store::default(), Layout:Subject::Layout::default(), Wire:Subject::Wire::default(), Shape:Subject::Shape::default(), Marker:std::marker::PhantomData }
	}
	/// Validate the body through the Kind hook.
	pub fn Validate(&self) -> Result<(), String> { Subject::Validate(&self.Body) }
	/// Verify equals validate for the core notice.
	pub fn Verify(&self) -> Result<(), String> { self.Validate() }
	/// Project the typed body row.
	pub fn Project(&self) -> Subject::Body { self.Body.clone() }
	/// Measure the notice as a one-line description.
	pub fn Measure_Text(&self) -> String { format!("notice {}:{}", Subject::Name, self.NoticeId) }
}

macro_rules! Notice_Kind {
	($Name:ident, $Label:expr, $Body:ty) => {
		/// Notice kind marker.
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub struct $Name;
		impl Kind for $Name {
			type Body = $Body;
			type Status = NoticeStatus::Enum;
			type Authority = String;
			type Rule = NoticePolicy;
			type Origin = NoticeOrigin;
			type Measure = u32;
			type Context = String;
			type Link = String;
			type Ability = String;
			type View = String;
			type Store = String;
			type Layout = String;
			type Wire = String;
			type Shape = String;
			const Name:&'static str = $Label;
		}
	};
}

Notice_Kind!(SurfaceKind, "SurfaceDescriptor", crate::Surface::Descriptor::Struct);
Notice_Kind!(TypeShapeKind, "TypeShape", crate::Surface::Schema::TypeShape::Struct);
Notice_Kind!(GapKind, "Gap", crate::Surface::Closure::Plan::Gap);
Notice_Kind!(HandlerKind, "Handler", crate::Surface::Descriptor::Struct);
Notice_Kind!(ProviderKind, "Provider", crate::Surface::Descriptor::Struct);
Notice_Kind!(StateKind, "State", crate::Surface::Descriptor::Struct);
Notice_Kind!(HandleKind, "ObjectHandle", crate::Surface::Descriptor::Struct);
Notice_Kind!(CommandKind, "Command", crate::Surface::Descriptor::Struct);
Notice_Kind!(WebviewKind, "WebviewMessage", crate::Surface::Descriptor::Struct);
Notice_Kind!(ExternalKind, "ExternalProtocol", crate::Surface::Descriptor::Struct);
Notice_Kind!(DerivationKind, "Derivation", crate::Surface::Descriptor::Struct);
Notice_Kind!(LocalKind, "Local", crate::Surface::Descriptor::Struct);
Notice_Kind!(ProcessKind, "Process", crate::Surface::Schema::ProcessRow::Struct);
Notice_Kind!(CompositionKind, "Composition", crate::Surface::Schema::CompositionRow::Struct);
Notice_Kind!(KnowledgeKind, "Knowledge", crate::Surface::Schema::KnowledgeRow::Struct);
Notice_Kind!(BufferKind, "Buffer", crate::Surface::Descriptor::Struct);
Notice_Kind!(CatalogKind, "Catalog", crate::Surface::Descriptor::Struct);
Notice_Kind!(GraphKind, "Graph", crate::Surface::Descriptor::Struct);

/// Effect kind parameterized by action and result types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectKind<Action, Result> { Marker:std::marker::PhantomData<fn() -> (Action, Result)> }
impl<Action, Result> Default for EffectKind<Action, Result> { fn default() -> Self { Self { Marker:std::marker::PhantomData } } }
impl<Action:'static, Result:'static> Kind for EffectKind<Action, Result> {
	type Body = crate::Surface::Schema::EffectRow::Struct; type Status = NoticeStatus::Enum; type Authority = String; type Rule = NoticePolicy; type Origin = NoticeOrigin; type Measure = u32; type Context = String; type Link = String; type Ability = String; type View = String; type Store = String; type Layout = String; type Wire = String; type Shape = String;
	const Name:&'static str = "Effect";
}
/// Relation kind parameterized by relation marker R.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelationKind<R> { Marker:std::marker::PhantomData<fn() -> R> }
impl<R> Default for RelationKind<R> { fn default() -> Self { Self { Marker:std::marker::PhantomData } } }
impl<R:'static> Kind for RelationKind<R> {
	type Body = crate::Surface::Schema::RelationRow::Struct; type Status = NoticeStatus::Enum; type Authority = String; type Rule = NoticePolicy; type Origin = NoticeOrigin; type Measure = u32; type Context = String; type Link = String; type Ability = String; type View = String; type Store = String; type Layout = String; type Wire = String; type Shape = String;
	const Name:&'static str = "Relation";
}

/// Every concrete type is a Notice alias.
pub type SurfaceDescriptor = Notice<SurfaceKind>;
pub type TypeShape = Notice<TypeShapeKind>;
pub type Gap = Notice<GapKind>;
pub type Handler = Notice<HandlerKind>;
pub type Effect<Action, Result> = Notice<EffectKind<Action, Result>>;
pub type Provider = Notice<ProviderKind>;
pub type State = Notice<StateKind>;
pub type ObjectHandle = Notice<HandleKind>;
pub type Command = Notice<CommandKind>;
pub type WebviewMessage = Notice<WebviewKind>;
pub type ExternalProtocol = Notice<ExternalKind>;
pub type Derivation = Notice<DerivationKind>;
pub type Local = Notice<LocalKind>;
pub type Process = Notice<ProcessKind>;
pub type Composition = Notice<CompositionKind>;
pub type Knowledge = Notice<KnowledgeKind>;
pub type Buffer = Notice<BufferKind>;
pub type Catalog = Notice<CatalogKind>;
pub type Graph = Notice<GraphKind>;
pub type Edge<R> = Notice<RelationKind<R>>;

#[cfg(test)]
mod Test {
	use super::*;
	#[test]
	fn Notice_From_Body_Validates_Projects_And_Measures() {
		let Body = crate::Surface::Descriptor::Struct { ID:String::from("SurfaceDescriptor:x.y"), Kind:crate::Surface::Kind::Enum::MainThreadProtocol, Pattern:crate::Surface::Pattern::Enum::RequestResponse, Shape:String::from("x"), Member:String::from("y"), TypeSignature:String::from("x.y(): void"), Direction:String::from("ClientToHost"), Request:String::new(), Response:String::new(), Event:String::new(), Stream:String::new(), Handle:String::new(), Key:String::new(), Codec:String::from("Hosted::Boundary"), Owner:String::from("StockRenderer"), ReplyPolicy:String::from("Reply"), EffectPolicy:String::from("None"), Guard:String::from("OwnerGate"), SessionScope:String::from("Session"), Capability:String::new(), Tier:String::from("Stock"), Provenance:String::new(), Certificate:String::new(), Tests:String::new(), Family:String::new(), Source:String::new(), State:crate::Surface::State::Lifecycle::Enum::Described, Implementation:crate::Surface::State::Implementation::Enum::Stock, Verification:crate::Surface::State::Verification::Enum::Static, Weight:1, Tile:String::new(), Match:String::new(), Provider:String::new(), RowState:String::new() };
		let Notice = SurfaceDescriptor::From_Body(String::from("SurfaceDescriptor:x.y"), Body);
		assert!(Notice.Validate().is_ok());
		assert_eq!(Notice.Project().ID, "SurfaceDescriptor:x.y");
		assert!(Notice.Describe().contains("SurfaceDescriptor:"));
		assert!(Notice.Measure_Text().contains("notice SurfaceDescriptor:"));
	}
}