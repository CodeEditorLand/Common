//! # Common::NoticeSupport: supporting closed enums, views, traits and aliases over the one `Container<Subject: Kind>` row
//!
//! ## Container/Carrier algebra
//!
//! - The canonical core
//!   (`Container`/`Notice`/`Row`/`Item`/`Kind`/`Link`/`Edge`/`Relation`/
//!   `Facet`/ `Facets`/`Channel`/`Placeholder`/`Carrier`/`Sort`/`Entity`/
//!   `Atom`/`Universe`/`Nest`/measurement) lives in the domain-neutral
//!   `Carrier` crate (`Substrate/Carrier`) and is re-exported by
//!   `Common::Notice`; this module re-exports those names and keeps only domain
//!   supporting enums, views and traits.
//! ## Contract
//!
//! - One struct only: every collection/view/alias below reuses
//!   `crate::Notice::Notice<K>` or its row aliases; no parallel
//!   primitive/store/registry exists.
//! - Supporting enums are closed typed families (Authority, Ability, View,
//!   Store, Layout, Wire, Shape/Pattern, ChannelKind) with
//!   `ALL`/`As_Str`/`From_Str`; they carry no VS Code fact table (rows are
//!   derived from upstream facts through Rest -> Store -> Maintain).
//! - `ChannelSubject`/`Channel`/`ChannelRow` add the channel model carried by
//!   Notice (ChannelID/Key/Kind/Route/Table/Dispatch/Policy/Filter/Subscriber/
//!   Direction/Scope/
//!   Correlation/Sequence/Retention/Backpressure/Ack/Reply/Wire/Codec/Event/
//!   Message).
//! - Views (`NoticeSet`, `NoticeList`, `NoticePipeline`,
//!   `NoticeCompositionView`, `NoticeGate`, `NoticeValidator`,
//!   `NoticeProjection`, `NoticeVisitor`) are typed views over `Row<Subject>`
//!   (default `Row<SurfaceKind>`); `NoticeRow`/`NoticeBody` aliases are
//!   deleted.
//! - Canonical primitives live in `crate::Notice`: `Notice<Subject: Kind>` row,
//!   `Link<R>`/`Edge<R>` = `Container<RelationSubject<R>>` join,
//!   `Facet`/`Facets`/`FacetsFacet`, `Channel`/`ChannelSubject`; this module
//!   re-exports them (`Link`, `Edge`, `Channel`, facet aliases, `FacetRow`,
//!   `Facets`, `Contains`/`PartOf`) and keeps only supporting closed enums,
//!   views (`NoticeSet`/`NoticeList`/`NoticePipeline`),
//!   visitor/gate/validator/projection traits, and channel route/delivery rows
//!   + `NoticeChannelGate`/`NoticeChannelValidator`.
//!
//! ## Limits
//!
//! - Type declarations and aliases only; generation stays with Maintain
//!   Derive/Codegen.

// Closed authority family for Notice rows.
::Carrier::Define_Closed_Module!(
	NoticeAuthorityKind,

	StockRenderer,

	Mountain,

	Node,

	External,

	Maintain,

	Rest
);

// Closed ability family.
::Carrier::Define_Closed_Module!(
	NoticeAbilityKind,

	Read,

	Write,

	Seek,

	Stream,

	Fold,

	Index,

	Validate,

	Project
);

// Closed view family.
::Carrier::Define_Closed_Module!(
	NoticeViewKind,

	Read,

	Seek,

	Stream,

	Window,

	Ring,

	Slice
);

// Closed store family.
::Carrier::Define_Closed_Module!(
	NoticeStoreKind,

	Vec,

	Ring,

	Bytes,

	Columnar,

	Redb,

	Mmap,

	Stream,

	Shard
);

// Closed layout family.
::Carrier::Define_Closed_Module!(
	NoticeLayoutKind,

	Row,

	Columnar,

	Packed,

	Sparse,

	Tiled,

	Tree,

	Graph,

	Index
);

// Closed wire family.
::Carrier::Define_Closed_Module!(
	NoticeWireKind,

	Identity,

	HostedBoundary,

	CrossLanguage,

	Compressed,

	Wire,

	Disk
);

/// Compatibility alias: the one closed pattern enum is
/// `Surface::Pattern::Enum`.
///
/// The former `NoticePatternKind::Enum` duplicated the Surface pattern set; it
/// now re-exports the canonical closed enum (no second pattern taxonomy).
pub mod NoticePatternKind {
	/// Canonical closed pattern enum (`crate::Surface::Pattern::Enum`).
	pub use crate::Surface::Pattern::Enum;
}

// Marker subject for one upstream fact row Container.
crate::Define_Notice_Kind!(
	FactSubject,

	"Fact",

	crate::Surface::Descriptor::Struct
);

/// Typed fact row alias.
pub type Fact = crate::Surface::Descriptor::Struct;

/// Typed upstream fact alias.
pub type Upstream = crate::Surface::Descriptor::Struct;

/// One platform signature gate row: re-export of the canonical Domain
/// graph row (one owner per concept).
pub use crate::Domain::PlatformSignature::Graph::{

	PlatformSignature,

	PlatformSignatureSchema,
};

/// One update signature policy row: re-export of the canonical Domain
/// graph row (one owner per concept).
pub use crate::Domain::UpdateSignature::Graph::{

	UpdateSignature,

	UpdateSignatureSchema,
};

/// Typed set of Notice rows.
pub type NoticeSet<Subject = crate::Notice::SurfaceKind> =
	Vec<crate::Notice::Row<Subject>>;

/// Typed list of Notice rows.
pub type NoticeList<Subject = crate::Notice::SurfaceKind> =
	Vec<crate::Notice::Row<Subject>>;

/// Typed pipeline of Notice rows.
pub type NoticePipeline<Subject = crate::Notice::SurfaceKind> =
	Vec<crate::Notice::Row<Subject>>;

/// Typed single Notice row.
pub type NoticeAny<Subject = crate::Notice::SurfaceKind> =
	crate::Notice::Row<Subject>;

/// Typed either view over two Notice row types.
pub type NoticeEither<A, B> = Result<A, B>;

/// Typed tuple of two Notice row types.
pub type NoticeTuple<A, B> = (A, B);

/// Visitor over Notice rows.
pub trait NoticeVisitor<
	Subject: crate::Notice::Kind = crate::Notice::SurfaceKind,

> {

	/// Visit one Notice row.
	fn Visit(&mut self, Row: &crate::Notice::Row<Subject>);
}

/// Gate over Notice rows.
pub trait NoticeGate<Subject: crate::Notice::Kind = crate::Notice::SurfaceKind>
{

	/// Check one Notice row.
	fn Check(&self, Row: &crate::Notice::Row<Subject>) -> Result<(), String>;
}

/// Validator over a Notice row set.
pub trait NoticeValidator<
	Subject: crate::Notice::Kind = crate::Notice::SurfaceKind,

> {

	/// Validate every Notice row.
	fn Validate(
		&self,

		Rows: &[crate::Notice::Row<Subject>],
	) -> Result<(), String>;
}

/// Projection over Notice rows.
pub trait NoticeProjection<
	Subject: crate::Notice::Kind = crate::Notice::SurfaceKind,

> {

	/// Project every Notice row to typed text.
	fn Project(&self, Rows: &[crate::Notice::Row<Subject>]) -> String;
}

/// Typed view of one Composition Notice with its member rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeCompositionView {

	/// Composition Notice.
	pub Composition: crate::Notice::Composition,

	/// Member Notice rows.
	pub Members: Vec<crate::Notice::Row<crate::Notice::SurfaceKind>>,
}

pub use crate::Notice::{

	Atom,

	AuditFacet,

	BufferFacet,

	Carrier,

	Channel,

	ChannelKindValue,

	ChannelNotice,

	ChannelSubject,

	Children,

	CompatibilityFacet,

	CompositionFacet,

	ConflictFacet,

	Container,

	ContainerBody,

	ContainerChangeSet,

	ContainerCount,

	ContainerDelta,

	ContainerDiff,

	ContainerDimension,

	ContainerDistribution,

	ContainerFields,

	ContainerGraph,

	ContainerHistogram,

	ContainerKind,

	ContainerMeasure,

	ContainerQuantity,

	ContainerRange,

	ContainerRate,

	ContainerRatio,

	ContainerRef,

	ContainerSample,

	ContainerScore,

	ContainerSeries,

	ContainerSpan,

	ContainerUnit,

	ContainerWeight,

	ContainerWindow,

	Contains,

	ContainsLink,

	DeliveryFacet,

	DiagnosticsFacet,

	Edge,

	Entity,

	EntityCarrier,

	EntityKind,

	EntitySort,

	EnvironmentFacet,

	ExtensionFacet,

	FacetRow,

	Facets,

	FacetsFacet,

	FeatureFacet,

	IdentityAccessFacet,

	IdentityFacet,

	Item,

	KnowledgeFacet,

	LifecycleFacet,

	Link,

	LinkRow,

	LocalizationFacet,

	Members,

	MetadataFacet,

	Nest,

	NoFacets,

	NoticeChannel,

	ObservationFacet,

	PartOf,

	PartOfLink,

	PerformanceFacet,

	Placeholder,

	PlaceholderFields,

	PlaceholderKind,

	PlaceholderState,

	PresentationFacet,

	ProcessFacet,

	Relation,

	RelationKind,

	RelationRow,

	RelationSubject,

	Row,

	SecurityFacet,

	SessionFacet,

	Sort,

	SortKind,

	TestEvidenceFacet,

	Universe,

	UniverseFields,

	UniverseSubject,

	VersionFacet,
};

// Canonical channel route/delivery rows are owned by crate::Notice
// (task-206); re-exported, no local copy.
pub use crate::Notice::{NoticeChannelDelivery, NoticeChannelRoute};

/// Gate over channel route rows.
pub trait NoticeChannelGate {

	/// Check one channel route row.
	fn Check(&self, Row: &NoticeChannelRoute) -> Result<(), String>;
}

/// Validator over channel route/delivery rows.
pub trait NoticeChannelValidator {

	/// Validate every channel route and delivery row.
	fn Validate(
		&self,

		Routes: &[NoticeChannelRoute],

		Deliveries: &[NoticeChannelDelivery],
	) -> Result<(), String>;
}

// ============================================================================
// Facet links over the core Notice facets (task-181/194 addendum)
// ============================================================================

// Facet relation markers and links are the core `crate::Notice::{Contains,
// PartOf}` relation markers and `crate::Notice::{Link, ContainsLink,
// PartOfLink}` aliases (ContainsLink = Link<Contains>, PartOfLink =
// Link<PartOf>); no local copy.

/// Builds the default Rule slot row (`Policy` guard, `Global` scope) for a
/// Container row.
#[inline]
#[must_use]
pub fn Rule_Of(Capability: &str, Tier: &str) -> RuleFields {

	RuleFields {
		Policy: String::from("Policy"),

		Guard: String::from("Policy"),

		Effect: String::new(),

		Reply: String::new(),

		Tier: Tier.to_string(),

		Capability: Capability.to_string(),
	}
}

/// Builds a guarded Rule slot row for a Container row.
#[inline]
#[must_use]
pub fn Guard_Rule_Of(Guard: &str, Capability: &str, Tier: &str) -> RuleFields {

	RuleFields {
		Policy: Guard.to_string(),

		Guard: Guard.to_string(),

		Effect: String::new(),

		Reply: String::new(),

		Tier: Tier.to_string(),

		Capability: Capability.to_string(),
	}
}

/// Builds the default Origin slot row for a producer.
#[inline]
#[must_use]
pub fn Origin_Of(Generator: &str) -> OriginFields {

	OriginFields {
		Generator: Generator.to_string(),

		Upstream_Version: String::new(),

		Upstream_Digest: String::new(),

		Certificate: String::new(),

		Source: String::new(),
	}
}

/// Builds an Origin slot row carrying upstream version and digest.
#[inline]
#[must_use]
pub fn Origin_Of_Upstream(
	Generator: &str,

	Version: &str,

	Digest: &str,
) -> OriginFields {

	OriginFields {
		Generator: Generator.to_string(),

		Upstream_Version: Version.to_string(),

		Upstream_Digest: Digest.to_string(),

		Certificate: String::new(),

		Source: String::new(),
	}
}

/// Wraps one body row as a typed Container row with standard
/// Status/Authority/Rule/Origin/Measure/Context slots.
#[inline]
#[must_use]
pub fn Wrap<Subject>(
	ID: String,

	Body: Subject::Body,

	Rule: RuleFields,

	Origin: OriginFields,
) -> Container<Subject>
where
	Subject: ContainerRow<
			Status = NoticeStatus::Enum,

			Authority = String,

			Rule = RuleFields,

			Origin = OriginFields,

			Measure = ContainerMeasure,

			Context = ContextFields,

		>,

	Subject::Body: Clone,

	Subject::Link: Default,

	Subject::Ability: Default,

	Subject::View: Default,

	Subject::Store: Default,

	Subject::Layout: Default,

	Subject::Wire: Default,

	Subject::Shape: Default,

	Subject::Channel: Default,

	Subject::Facets: Default, {

	let mut Row = Subject::Row_Of(ID, Body);

	Row.Status = NoticeStatus::Enum::Described;

	Row.Authority = String::from("Rest");

	Row.Rule = Rule;

	Row.Origin = Origin;

	Row.Measure = ContainerMeasure {
		Unit: ContainerUnit::One(),

		Count: ContainerCount::New(1),

		Weight: ContainerWeight::New(1),

		Coverage: ContainerRatio::Coverage(
			ContainerCount::New(1),

			ContainerCount::New(1),
		),

		Fulfillment: ContainerRatio::default(),

		Support_Score: ContainerScore::New(0.0, ContainerWeight::New(1)),

		Disabled: ContainerCount::Zero(),
	};

	Row.Context = ContextFields {
		Session: String::new(),

		Window: String::new(),

		Profile: String::new(),

		Variant: String::new(),

		Scope: String::from("Global"),
	};

	Row
}

/// Wraps one body row with default Rule and Origin slots.
#[inline]
#[must_use]
pub fn Wrap_Default<Subject>(
	ID: String,

	Body: Subject::Body,
) -> Container<Subject>
where
	Subject: ContainerRow<
			Status = NoticeStatus::Enum,

			Authority = String,

			Rule = RuleFields,

			Origin = OriginFields,

			Measure = ContainerMeasure,

			Context = ContextFields,

		>,

	Subject::Body: Clone,

	Subject::Link: Default,

	Subject::Ability: Default,

	Subject::View: Default,

	Subject::Store: Default,

	Subject::Layout: Default,

	Subject::Wire: Default,

	Subject::Shape: Default,

	Subject::Channel: Default,

	Subject::Facets: Default, {

	Wrap(ID, Body, RuleFields::default(), OriginFields::default())
}

/// Compile-time slot preset: zero-sized type carrying static Rule/Origin
/// labels.
pub trait SlotPreset {

	/// Capability label of the preset.
	const CAPABILITY: &'static str;

	/// Build tier label of the preset.
	const TIER: &'static str;

	/// Origin generator label of the preset.
	const GENERATOR: &'static str;

	/// Rule guard label; defaults to the policy guard.
	const GUARD: &'static str = "Policy";

	/// Builds the preset Rule slot row.
	#[inline]
	fn Rule() -> RuleFields {
		Guard_Rule_Of(Self::GUARD, Self::CAPABILITY, Self::TIER)
	}

	/// Builds the preset Origin slot row.
	#[inline]
	fn Origin() -> OriginFields { Origin_Of(Self::GENERATOR) }
}

/// Wraps one body row as a typed Container row using a compile-time slot
/// preset.
#[inline]
#[must_use]
pub fn Wrap_Preset<Subject, Preset: SlotPreset>(
	ID: String,

	Body: Subject::Body,
) -> Container<Subject>
where
	Subject: ContainerRow<
			Status = NoticeStatus::Enum,

			Authority = String,

			Rule = RuleFields,

			Origin = OriginFields,

			Measure = ContainerMeasure,

			Context = ContextFields,

		>,

	Subject::Body: Clone,

	Subject::Link: Default,

	Subject::Ability: Default,

	Subject::View: Default,

	Subject::Store: Default,

	Subject::Layout: Default,

	Subject::Wire: Default,

	Subject::Shape: Default,

	Subject::Channel: Default,

	Subject::Facets: Default, {

	Wrap(ID, Body, Preset::Rule(), Preset::Origin())
}

/// Applies an ID and Body closure to one iterator item, preserving closure
/// type inference for `Define_Rest_Projection!` sources.
#[inline]
#[must_use]
pub fn Wrap_Preset_Call<Subject, Preset, Item, ID, Body>(
	ID: ID,

	Body: Body,

	Row: Item,
) -> Container<Subject>
where
	Subject: ContainerRow<
			Status = NoticeStatus::Enum,

			Authority = String,

			Rule = RuleFields,

			Origin = OriginFields,

			Measure = ContainerMeasure,

			Context = ContextFields,

		>,

	Preset: SlotPreset,

	Subject::Body: Clone,

	Subject::Link: Default,

	Subject::Ability: Default,

	Subject::View: Default,

	Subject::Store: Default,

	Subject::Layout: Default,

	Subject::Wire: Default,

	Subject::Shape: Default,

	Subject::Channel: Default,

	Subject::Facets: Default,

	Item: Clone,

	ID: FnOnce(Item) -> String,

	Body: FnOnce(Item) -> Subject::Body, {

	Wrap_Preset::<Subject, Preset>(ID(Row.clone()), Body(Row.clone()))
}

/// Applies ID and Body closures to one iterator item without requiring `Copy`,
/// borrowing the item for the ID closure and moving it for the Body closure.
#[inline]
#[must_use]
pub fn Wrap_Preset_Call_NonCopy<Subject, Preset, Item, ID, Body>(
	ID: ID,

	Body: Body,

	Row: Item,
) -> Container<Subject>
where
	Subject: ContainerRow<
			Status = NoticeStatus::Enum,

			Authority = String,

			Rule = RuleFields,

			Origin = OriginFields,

			Measure = ContainerMeasure,

			Context = ContextFields,

		>,

	Preset: SlotPreset,

	Subject::Body: Clone,

	Subject::Link: Default,

	Subject::Ability: Default,

	Subject::View: Default,

	Subject::Store: Default,

	Subject::Layout: Default,

	Subject::Wire: Default,

	Subject::Shape: Default,

	Subject::Channel: Default,

	Subject::Facets: Default,

	ID: FnOnce(&Item) -> String,

	Body: FnOnce(Item) -> Subject::Body, {

	Wrap_Preset::<Subject, Preset>(ID(&Row), Body(Row))
}

/// Applies ID, Body, Rule and Origin closures to one iterator item, preserving
/// closure type inference for `Define_Rest_Projection!` dynamic sources.
#[inline]
#[must_use]
pub fn Wrap_Call<Subject, Item, ID, Body, Rule, Origin>(
	ID: ID,

	Body: Body,

	Rule: Rule,

	Origin: Origin,

	Row: Item,
) -> Container<Subject>
where
	Subject: ContainerRow<
			Status = NoticeStatus::Enum,

			Authority = String,

			Rule = RuleFields,

			Origin = OriginFields,

			Measure = ContainerMeasure,

			Context = ContextFields,

		>,

	Subject::Body: Clone,

	Subject::Link: Default,

	Subject::Ability: Default,

	Subject::View: Default,

	Subject::Store: Default,

	Subject::Layout: Default,

	Subject::Wire: Default,

	Subject::Shape: Default,

	Subject::Channel: Default,

	Subject::Facets: Default,

	Item: Clone,

	ID: FnOnce(Item) -> String,

	Body: FnOnce(Item) -> Subject::Body,

	Rule: FnOnce(Item) -> RuleFields,

	Origin: FnOnce(Item) -> OriginFields, {

	Wrap::<Subject>(
		ID(Row.clone()),

		Body(Row.clone()),

		Rule(Row.clone()),

		Origin(Row.clone()),
	)
}

#[cfg(test)]
mod Test {
	use super::{
		Guard_Rule_Of,
		Origin_Of,
		Origin_Of_Upstream,
		Rule_Of,
		SlotPreset,
		Wrap,
		Wrap_Default,
		Wrap_Preset,
	};

	use crate::Notice::{Container, Kind, NoticeStatus, RuleFields};

	#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
	struct SampleKind;

	impl Kind for SampleKind {
		type Body = String;

		type Status = NoticeStatus::Enum;

		type Authority = String;

		type Rule = RuleFields;

		type Origin = crate::Notice::OriginFields;

		type Measure = crate::Notice::ContainerMeasure;

		type Context = crate::Notice::ContextFields;

		type Link = crate::Notice::LinkFields;

		type Ability = crate::Notice::AbilityFields;

		type View = crate::Notice::ViewFields;

		type Store = crate::Notice::StoreFields;

		type Layout = crate::Notice::LayoutFields;

		type Wire = crate::Notice::WireFields;

		type Shape = crate::Notice::ShapeFields;

		type Channel = crate::Notice::Channel;

		type Facets = crate::Notice::NoFacets;

		const Name: &'static str = "Sample";

		fn Validate(Body: &Self::Body) -> Result<(), String> {
			if Body.trim().is_empty() {
				Err(String::from("sample body must not be empty"))
			} else {
				Ok(())
			}
		}
	}

	#[test]
	fn Wrap_Projects_Typed_Slots_And_Validates() {
		let Wrapped = Wrap::<SampleKind>(
			String::from("Sample/one"),

			String::from("body"),

			Rule_Of("Sample", "All"),

			Origin_Of("Rest.Test"),
		);

		assert_eq!(Wrapped.NoticeID, "Sample/one");

		assert_eq!(Wrapped.Status, NoticeStatus::Enum::Described);

		assert_eq!(Wrapped.Authority, "Rest");

		assert_eq!(Wrapped.Rule.Capability, "Sample");

		assert_eq!(Wrapped.Origin.Generator, "Rest.Test");

		assert_eq!(Wrapped.Measure.Count.Value(), 1);

		assert_eq!(Wrapped.Context.Scope, "Global");

		assert!(Wrapped.Validate().is_ok());

		let Default_Wrapped = Wrap_Default::<SampleKind>(
			String::from("Sample/two"),

			String::from("body"),
		);

		assert!(Default_Wrapped.Validate().is_ok());

		assert_eq!(Default_Wrapped.Rule, RuleFields::default());
	}

	#[test]
	fn Guarded_Rule_And_Upstream_Origin_Carry_Typed_Fields() {
		let Rule = Guard_Rule_Of("Declared", "Substitute.Contract", "All");

		assert_eq!(Rule.Guard, "Declared");

		assert_eq!(Rule.Policy, "Declared");

		let Origin = Origin_Of_Upstream("Rest.Test", "1.0.0", "digest");

		assert_eq!(Origin.Upstream_Version, "1.0.0");

		assert_eq!(Origin.Upstream_Digest, "digest");

		assert_eq!(Origin_Of("Rest.Test").Generator, "Rest.Test");
	}

	struct SamplePreset;

	impl SlotPreset for SamplePreset {
		const CAPABILITY: &'static str = "Sample";

		const TIER: &'static str = "All";

		const GENERATOR: &'static str = "Rest.Test";
	}

	#[test]
	fn Wrap_Preset_Projects_Static_Slot_Labels() {
		let Wrapped = Wrap_Preset::<SampleKind, SamplePreset>(
			String::from("Sample/preset"),

			String::from("body"),
		);

		assert_eq!(Wrapped.Rule.Capability, "Sample");

		assert_eq!(Wrapped.Rule.Tier, "All");

		assert_eq!(Wrapped.Origin.Generator, "Rest.Test");

		assert_eq!(SamplePreset::Rule().Guard, "Policy");

		assert!(Wrapped.Validate().is_ok());
	}

	#[test]
	fn NegativeControl_Invalid_Body_Is_Refused() {
		let Wrapped = Wrap::<SampleKind>(
			String::from("Sample/bad"),

			String::new(),

			Rule_Of("Sample", "All"),

			Origin_Of("Rest.Test"),
		);

		assert!(Wrapped.Validate().is_err());
	}
}

use crate::Notice::{
	ContainerRow,
	ContextFields,
	Kind,
	NoticeStatus,
	OriginFields,
	RuleFields,
};
