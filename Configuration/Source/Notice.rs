//! # Common::Notice: the SINGLE singular generic struct primitive
//!
//! ## Contract
//! - `Notice<Subject: Kind, Body, Authority, Rule, Origin, Measure, Context, Link, Ability, View, Store, Layout, Wire, Shape>` is the one generic struct; `Kind` carries the associated Body/Authority/Rule/Origin/Measure/Context/Link/Ability/View/Store/Layout/Wire/Shape types and `Name`.
//! - Every concrete type is an alias: SurfaceDescriptor = Notice<SurfaceKind>, TypeShape = Notice<TypeShapeKind>, Gap = Notice<GapKind>, Handler = Notice<HandlerKind>, Effect<Action,Result> = Notice<EffectKind<Action,Result>>, Provider, State, ObjectHandle, Command, WebviewMessage, ExternalProtocol, Derivation, Local, Process, Composition, Knowledge, Buffer, Catalog, Graph, Link<R> = Notice<RelationKind<R>>, Edge<R> = Link<R>.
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
/// Notice channel subject kind: `Notice<ChannelSubject>` is one typed channel notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChannelSubject;
impl Kind for ChannelSubject {
	type Body = Channel; type Status = NoticeStatus::Enum; type Authority = String; type Rule = NoticePolicy; type Origin = NoticeOrigin; type Measure = u32; type Context = String; type Link = String; type Ability = String; type View = String; type Store = String; type Layout = String; type Wire = String; type Shape = String; type Channel = Channel;
	type Facets = NoFacets;
	const Name:&'static str = "Channel";
}
/// Channel notice alias: Notice<ChannelSubject>.
pub type ChannelNotice = Notice<ChannelSubject>;
/// Channel kind taxonomy.
pub mod ChannelKind {
	/// Kind of a notice channel.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, serde::Serialize, serde::Deserialize)]
	pub enum Enum { #[default] Channel, RequestResponse, Notification, Event, Stream, Command, WebviewMessage, ExternalProtocol, Local, WindIpc, MainThreadProtocol, ExtHostRpc, SkyEvent, Topic, Endpoint, Route, InProcess, Callback, Signal }
	impl Enum {
		/// Every channel kind.
		pub const ALL:&[Enum] = &[Enum::Channel, Enum::RequestResponse, Enum::Notification, Enum::Event, Enum::Stream, Enum::Command, Enum::WebviewMessage, Enum::ExternalProtocol, Enum::Local, Enum::WindIpc, Enum::MainThreadProtocol, Enum::ExtHostRpc, Enum::SkyEvent, Enum::Topic, Enum::Endpoint, Enum::Route, Enum::InProcess, Enum::Callback, Enum::Signal];
		/// Canonical channel kind label.
		pub const fn As_Str(self) -> &'static str { match self { Enum::Channel => "Channel", Enum::RequestResponse => "RequestResponse", Enum::Notification => "Notification", Enum::Event => "Event", Enum::Stream => "Stream", Enum::Command => "Command", Enum::WebviewMessage => "WebviewMessage", Enum::ExternalProtocol => "ExternalProtocol", Enum::Local => "Local", Enum::WindIpc => "WindIpc", Enum::MainThreadProtocol => "MainThreadProtocol", Enum::ExtHostRpc => "ExtHostRpc", Enum::SkyEvent => "SkyEvent", Enum::Topic => "Topic", Enum::Endpoint => "Endpoint", Enum::Route => "Route", Enum::InProcess => "InProcess", Enum::Callback => "Callback", Enum::Signal => "Signal" } }
		/// Parses the canonical channel kind label.
		pub fn From_Str(Text:&str) -> Option<Self> { Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text) }
	}
}
/// Notice channel aliases: ChannelKind/ChannelId/Route/Table/Dispatch/Policy/Filter/Subscriber/Direction/Scope/Correlation/Sequence/Retention/Backpressure/Ack/Reply/Wire/Codec/Event/Message.
pub type ChannelKindValue = ChannelKind::Enum;
pub type ChannelKindType = ChannelKind::Enum;
pub type ChannelId = String;
pub type ChannelKey = String;
pub type Route = String;
pub type Table = String;
pub type Dispatch = String;
pub type Policy = String;
pub type Filter = String;
pub type Subscriber = String;
pub type Direction = String;
pub type Scope = String;
pub type Correlation = String;
pub type Sequence = u64;
pub type Retention = String;
pub type Backpressure = String;
pub type Ack = String;
pub type Reply = String;
pub type Wire = String;
pub type Codec = String;
pub type Event = String;
pub type Message = String;
/// One typed notice channel: route/transport/delivery model carried by a Notice.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Channel {
	/// Channel kind.
	pub ChannelKind:ChannelKind::Enum,
	/// Channel identity.
	pub ChannelId:ChannelId,
	/// Route identity.
	pub Route:Route,
	/// Owning table.
	pub Table:Table,
	/// Dispatch identity.
	pub Dispatch:Dispatch,
	/// Delivery policy.
	pub Policy:Policy,
	/// Subscriber filter.
	pub Filter:Filter,
	/// Subscriber identity.
	pub Subscriber:Subscriber,
	/// Direction label.
	pub Direction:Direction,
	/// Scope label.
	pub Scope:Scope,
	/// Correlation identity.
	pub Correlation:Correlation,
	/// Sequence number.
	pub Sequence:Sequence,
	/// Retention policy.
	pub Retention:Retention,
	/// Backpressure policy.
	pub Backpressure:Backpressure,
	/// Ack policy.
	pub Ack:Ack,
	/// Reply policy.
	pub Reply:Reply,
	/// Wire/carrier label.
	pub Wire:Wire,
	/// Codec identity.
	pub Codec:Codec,
	/// Event label.
	pub Event:Event,
	/// Message label.
	pub Message:Message,
	/// Delivery priority.
	pub Priority:String,
	/// Ordering policy.
	pub Ordering:String,
	/// Compression policy.
	pub Compression:String,
	/// Transport hint.
	pub Transport_Hint:String,
}
/// Notice channel type alias (the Channel generic/field type).
pub type NoticeChannel = Channel;

/// Facet row type for Identity/Metadata/Lifecycle/Observation/Security/Version/Presentation/TestEvidence/Delivery/Process facets.
pub mod FacetRow {
	/// One typed facet row.
	#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
	pub struct Struct { pub ID:String, pub Name:String, pub Value:String, pub Provenance:String }
}
/// No facets default (fields can be added through Facets without exploding Notice generics).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct NoFacets;
/// Facet collection carried by Notice: Identity/Metadata/Lifecycle/Observation/Security/Version/Presentation/TestEvidence/Delivery/Process facets (linked by Contains/PartOf).
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Facets {
	/// Identity facet.
	pub Identity:String,
	/// Facets facet.
	pub Facets:String,
	/// Metadata facet.
	pub Metadata:String,
	/// Lifecycle facet.
	pub Lifecycle:String,
	/// Observation facet.
	pub Observation:String,
	/// Security facet.
	pub Security:String,
	/// Version facet.
	pub Version:String,
	/// Presentation facet.
	pub Presentation:String,
	/// Test-evidence facet.
	pub Test_Evidence:String,
	/// Delivery facet.
	pub Delivery:String,
	/// Process facet.
	pub Process:String,
	/// Composition facet.
	pub Composition:String,
	/// Knowledge facet.
	pub Knowledge:String,
	/// Buffer facet.
	pub Buffer:String,
	/// Compatibility facet.
	pub Compatibility:String,
	/// Performance facet.
	pub Performance:String,
	/// Localization facet.
	pub Localization:String,
	/// Environment facet.
	pub Environment:String,
	/// Session facet.
	pub Session:String,
	/// Audit facet.
	pub Audit:String,
	/// Feature facet.
	pub Feature:String,
	/// Conflict facet.
	pub Conflict:String,
	/// Diagnostics facet.
	pub Diagnostics:String,
	/// Extension facet.
	pub Extension:String,
	/// Identity-access facet.
	pub Identity_Access:String,
}
/// Richer typed field rows for Rule/Origin/Measure/Context/Link/Ability/View/Store/Layout/Wire/Shape.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct RuleFields { pub Policy:String, pub Guard:String, pub Effect:String, pub Reply:String, pub Tier:String, pub Capability:String }
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct OriginFields { pub Generator:String, pub Upstream_Version:String, pub Upstream_Digest:String, pub Certificate:String, pub Source:String }
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)] pub struct MeasureFields { pub Count:u64, pub Weight:u64, pub Support_Score:f64, pub Coverage:String, pub Disabled:u64 }
impl Eq for MeasureFields {}
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct ContextFields { pub Session:String, pub Window:String, pub Profile:String, pub Variant:String, pub Scope:String }
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct LinkFields { pub Relation:String, pub Target:String, pub Label:String, pub Part_Of:String, pub Contains:String }
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct AbilityFields { pub Capability:String, pub Tier:String, pub Gate:String, pub Authority:String }
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct ViewFields { pub Kind:String, pub Selector:String, pub Projection:String, pub Owner:String }
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct StoreFields { pub Owner:String, pub Kind:String, pub Key:String, pub Shard:String, pub Version:String }
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct LayoutFields { pub Kind:String, pub Backing:String, pub Cursor:String, pub Shard:String }
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct WireFields { pub Codec:String, pub Transport:String, pub Direction:String, pub Framing:String }
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)] pub struct ShapeFields { pub Name:String, pub Kind:String, pub Signature:String, pub Pattern:String }
/// Facet Notice aliases (Identity/Metadata/Lifecycle/Observation/Security/Version/Presentation/TestEvidence/Delivery/Process).
macro_rules! Notice_Kind {
	($Name:ident, $Label:expr, $Body:ty) => {
		/// Notice kind marker.
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub struct $Name;
		impl Kind for $Name {
			type Body = $Body;
			type Status = NoticeStatus::Enum;
			type Authority = String;
			type Rule = RuleFields;
			type Origin = OriginFields;
			type Measure = MeasureFields;
			type Context = ContextFields;
			type Link = LinkFields;
			type Ability = AbilityFields;
			type View = ViewFields;
			type Store = StoreFields;
			type Layout = LayoutFields;
			type Wire = WireFields;
			type Shape = ShapeFields;
			type Channel = Channel;
			type Facets = NoFacets;
			const Name:&'static str = $Label;
		}
	};
}
Notice_Kind!(IdentityFacetKind, "IdentityFacet", FacetRow::Struct);
Notice_Kind!(FacetsFacetKind, "FacetsFacet", FacetRow::Struct);
Notice_Kind!(MetadataFacetKind, "MetadataFacet", FacetRow::Struct);
Notice_Kind!(LifecycleFacetKind, "LifecycleFacet", FacetRow::Struct);
Notice_Kind!(ObservationFacetKind, "ObservationFacet", FacetRow::Struct);
Notice_Kind!(SecurityFacetKind, "SecurityFacet", FacetRow::Struct);
Notice_Kind!(VersionFacetKind, "VersionFacet", FacetRow::Struct);
Notice_Kind!(PresentationFacetKind, "PresentationFacet", FacetRow::Struct);
Notice_Kind!(TestEvidenceFacetKind, "TestEvidenceFacet", FacetRow::Struct);
Notice_Kind!(DeliveryFacetKind, "DeliveryFacet", FacetRow::Struct);
Notice_Kind!(ProcessFacetKind, "ProcessFacet", FacetRow::Struct);
pub type IdentityFacet = Notice<IdentityFacetKind>;
pub type FacetsFacet = Notice<FacetsFacetKind>;
pub type MetadataFacet = Notice<MetadataFacetKind>;
pub type LifecycleFacet = Notice<LifecycleFacetKind>;
pub type ObservationFacet = Notice<ObservationFacetKind>;
pub type SecurityFacet = Notice<SecurityFacetKind>;
pub type VersionFacet = Notice<VersionFacetKind>;
pub type PresentationFacet = Notice<PresentationFacetKind>;
pub type TestEvidenceFacet = Notice<TestEvidenceFacetKind>;
pub type DeliveryFacet = Notice<DeliveryFacetKind>;
pub type ProcessFacet = Notice<ProcessFacetKind>;
pub type NoticeFacets = Facets;
Notice_Kind!(CompositionFacetKind, "CompositionFacet", FacetRow::Struct);
Notice_Kind!(KnowledgeFacetKind, "KnowledgeFacet", FacetRow::Struct);
Notice_Kind!(BufferFacetKind, "BufferFacet", FacetRow::Struct);
Notice_Kind!(CompatibilityFacetKind, "CompatibilityFacet", FacetRow::Struct);
Notice_Kind!(PerformanceFacetKind, "PerformanceFacet", FacetRow::Struct);
Notice_Kind!(LocalizationFacetKind, "LocalizationFacet", FacetRow::Struct);
Notice_Kind!(EnvironmentFacetKind, "EnvironmentFacet", FacetRow::Struct);
Notice_Kind!(SessionFacetKind, "SessionFacet", FacetRow::Struct);
Notice_Kind!(AuditFacetKind, "AuditFacet", FacetRow::Struct);
Notice_Kind!(FeatureFacetKind, "FeatureFacet", FacetRow::Struct);
Notice_Kind!(ConflictFacetKind, "ConflictFacet", FacetRow::Struct);
Notice_Kind!(DiagnosticsFacetKind, "DiagnosticsFacet", FacetRow::Struct);
Notice_Kind!(ExtensionFacetKind, "ExtensionFacet", FacetRow::Struct);
Notice_Kind!(IdentityAccessFacetKind, "IdentityAccessFacet", FacetRow::Struct);
pub type CompositionFacet = Notice<CompositionFacetKind>;
pub type KnowledgeFacet = Notice<KnowledgeFacetKind>;
pub type BufferFacet = Notice<BufferFacetKind>;
pub type CompatibilityFacet = Notice<CompatibilityFacetKind>;
pub type PerformanceFacet = Notice<PerformanceFacetKind>;
pub type LocalizationFacet = Notice<LocalizationFacetKind>;
pub type EnvironmentFacet = Notice<EnvironmentFacetKind>;
pub type SessionFacet = Notice<SessionFacetKind>;
pub type AuditFacet = Notice<AuditFacetKind>;
pub type FeatureFacet = Notice<FeatureFacetKind>;
pub type ConflictFacet = Notice<ConflictFacetKind>;
pub type DiagnosticsFacet = Notice<DiagnosticsFacetKind>;
pub type ExtensionFacet = Notice<ExtensionFacetKind>;
pub type IdentityAccessFacet = Notice<IdentityAccessFacetKind>;
/// Core PartOf relation re-export and facet link aliases (facets linked by Contains/PartOf).
pub use crate::Surface::Graph::{Contains, PartOf};
pub type ContainsLink = Link<Contains>;
pub type PartOfLink = Link<PartOf>;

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
	type Channel;
	type Facets;
	const Name:&'static str;
	fn Columns() -> &'static [&'static str] { &[] }
	fn Validate(_Body:&Self::Body) -> Result<(), String> { Ok(()) }
}

/// The SINGLE singular generic struct Notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice<Subject:Kind, Body = <Subject as Kind>::Body, Status = <Subject as Kind>::Status, Authority = <Subject as Kind>::Authority, Rule = <Subject as Kind>::Rule, Origin = <Subject as Kind>::Origin, Measure = <Subject as Kind>::Measure, Context = <Subject as Kind>::Context, Channel = <Subject as Kind>::Channel, Link = <Subject as Kind>::Link, Ability = <Subject as Kind>::Ability, View = <Subject as Kind>::View, Store = <Subject as Kind>::Store, Layout = <Subject as Kind>::Layout, Wire = <Subject as Kind>::Wire, Shape = <Subject as Kind>::Shape, Facets = <Subject as Kind>::Facets> {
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
	/// Typed channel (route/transport/delivery model).
	pub Channel:Channel,
	/// Typed facets (default NoFacets).
	pub Facets:Facets,
	Marker:std::marker::PhantomData<fn() -> Subject>,
}

impl<Subject:Kind, Body, Status, Authority, Rule, Origin, Measure, Context, Channel, Link, Ability, View, Store, Layout, Wire, Shape, Facets> Notice<Subject, Body, Status, Authority, Rule, Origin, Measure, Context, Channel, Link, Ability, View, Store, Layout, Wire, Shape, Facets> {
	/// Builds one notice with explicit fields.
	#[allow(clippy::too_many_arguments)]
	pub fn New(NoticeId:String, Body:Body, Status:Status, Authority:Authority, Rule:Rule, Origin:Origin, Measure:Measure, Context:Context, Link:Link, Ability:Ability, View:View, Store:Store, Layout:Layout, Wire:Wire, Shape:Shape, Channel:Channel, Facets:Facets) -> Self {
		Self { NoticeId, Body, Status, Authority, Rule, Origin, Measure, Context, Link, Ability, View, Store, Layout, Wire, Shape, Channel, Facets, Marker:std::marker::PhantomData }
	}
	/// Describe the notice.
	pub fn Describe(&self) -> String where Subject:Kind, Body:std::fmt::Debug { format!("{}:{}", Subject::Name, self.NoticeId) }
}

impl<Subject:Kind> Notice<Subject, Subject::Body, Subject::Status, Subject::Authority, Subject::Rule, Subject::Origin, Subject::Measure, Subject::Context, Subject::Channel, Subject::Link, Subject::Ability, Subject::View, Subject::Store, Subject::Layout, Subject::Wire, Subject::Shape, Subject::Facets>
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
	Subject::Channel:Default,
	Subject::Facets:Default,
{
	/// Builds one notice from identity and body with default authority/rule/origin/measure/context/link/ability/view/store/layout/wire/shape.
	pub fn From_Body(NoticeId:String, Body:Subject::Body) -> Self {
		Self { NoticeId, Body, Status:Subject::Status::default(), Authority:Subject::Authority::default(), Rule:Subject::Rule::default(), Origin:Subject::Origin::default(), Measure:Subject::Measure::default(), Context:Subject::Context::default(), Link:Subject::Link::default(), Ability:Subject::Ability::default(), View:Subject::View::default(), Store:Subject::Store::default(), Layout:Subject::Layout::default(), Wire:Subject::Wire::default(), Shape:Subject::Shape::default(), Channel:Subject::Channel::default(), Facets:Subject::Facets::default(), Marker:std::marker::PhantomData }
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
Notice_Kind!(CompositionKind, "Composition", crate::Surface::Schema::KnowledgeRow::Struct);
Notice_Kind!(KnowledgeKind, "Knowledge", crate::Surface::Schema::KnowledgeRow::Struct);
Notice_Kind!(BufferKind, "Buffer", crate::Surface::Descriptor::Struct);
Notice_Kind!(CatalogKind, "Catalog", crate::Surface::Descriptor::Struct);
Notice_Kind!(GraphKind, "Graph", crate::Surface::Descriptor::Struct);

/// Effect kind parameterized by action and result types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectKind<Action, Result> { Marker:std::marker::PhantomData<fn() -> (Action, Result)> }
impl<Action, Result> Default for EffectKind<Action, Result> { fn default() -> Self { Self { Marker:std::marker::PhantomData } } }
impl<Action:'static, Result:'static> Kind for EffectKind<Action, Result> {
	type Body = crate::Surface::Schema::EffectRow::Struct; type Status = NoticeStatus::Enum; type Authority = String; type Rule = NoticePolicy; type Origin = NoticeOrigin; type Measure = u32; type Context = String; type Link = String; type Ability = String; type View = String; type Store = String; type Layout = String; type Wire = String; type Shape = String; type Channel = Channel;
	type Facets = NoFacets;
	const Name:&'static str = "Effect";
}
/// Relation kind parameterized by relation marker R.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelationKind<R> { Marker:std::marker::PhantomData<fn() -> R> }
impl<R> Default for RelationKind<R> { fn default() -> Self { Self { Marker:std::marker::PhantomData } } }
impl<R:'static> Kind for RelationKind<R> {
	type Body = crate::Surface::Schema::RelationRow::Struct; type Status = NoticeStatus::Enum; type Authority = String; type Rule = NoticePolicy; type Origin = NoticeOrigin; type Measure = u32; type Context = String; type Link = String; type Ability = String; type View = String; type Store = String; type Layout = String; type Wire = String; type Shape = String; type Channel = Channel;
	type Facets = NoFacets;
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
/// Canonical typed relation join: `Link<R>` is the Notice row for relation marker `R`.
pub type Link<R> = Notice<RelationKind<R>>;
/// Compatibility alias: `Edge<R>` is `Link<R>` (the Notice relation row; `Surface::Graph::Edge<R>` stays the graph-level join).
pub type Edge<R> = Link<R>;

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
