//! # Common::Notice: domain subjects over the canonical Carrier Container/Carrier core
//!
//! ## Contract
//!
//! - The generic core lives in the domain-neutral `Carrier` crate
//!   (`Substrate/Carrier`): `Container<Subject: Kind>` universal
//!   row/constructor, `Notice<Subject> = Container<Subject>` (Item role),
//!   `Row<Subject> = Container<Subject>`, `Item<Subject> = Container<Subject>`,
//!   `Kind` schema trait (Body, Status, Authority, Rule, Origin, Measure,
//!   Context, Channel, Link, Ability, View, Store, Layout, Wire, Shape, Facets,
//!   Name), `Link<R>`/`Edge<R>`, `RelationKind::Enum` + `Relation` markers,
//!   `Facet`/`Facets`/`FacetRow`, `Channel`/`NoticeChannelRoute`/
//!   `NoticeChannelDelivery`,
//!   `Placeholder`/`PlaceholderState`/`PlaceholderFields`, `Carrier<S: Sort>`/
//!   `Entity`/`Atom`/`Universe`/`Nest`/`ContainerKind`/`ContainerRef`/
//!   `ContainerGraph`/`Members`/ `Children`, and the Container measurement
//!   algebra (`ContainerUnit`/`ContainerCount`/
//!   `ContainerWeight`/`ContainerRatio`/`ContainerDimension`/
//!   `ContainerMeasure`/`ContainerRange`/ `ContainerDelta`/...). This module
//!   re-exports all of it (`pub use ::Carrier::*;` plus the explicit
//!   closed-family macro re-exports below) and adds the domain subjects and
//!   aliases.
//! - Domain subjects (one per distinct body schema; no duplicate Surface-shaped
//!   subjects): `SurfaceKind` (Body `Surface::Descriptor::Struct`, validator
//!   `Surface::Validate::Descriptor`), `TypeShapeKind`
//!   (`Surface::TypeShape::Struct`), `GapKind` (`Surface::Gap::Row`),
//!   `ProcessKind` (`Surface::Process::Row`), `CompositionKind`/`KnowledgeKind`
//!   (`Surface::Knowledge::Row`), `EffectKind<Action, Result>`
//!   (`Surface::Effect::Row`). Surface-shaped domain rows (handler, provider,
//!   state, object handle, command, webview message, external protocol,
//!   derivation, local) are all `SurfaceKind` rows classified by
//!   `Surface::Functionality::Family_Of` into the closed `FunctionalityFamily`;
//!   generic buffer/catalog/graph containers are the Carrier
//!   `ContainerGraph`/collection owners.
//! - Every domain alias is a Container alias: SurfaceDescriptor =
//!   Notice<SurfaceKind>, TypeShape, Gap, Effect<Action, Result>, Process,
//!   Composition, Knowledge.
//! - `Define_Notice_Kind!` is the one public macro deriving a domain Kind
//!   subject with the canonical slots and optional body validation hook.
//! - `NoticeBody`/`NoticeRow` compatibility aliases are deleted: use
//!   `Row<SurfaceKind>`/`Container<SurfaceKind>` for the typed Container row
//!   and `Surface::Descriptor::Struct` for the body row.
//!
//! ## Limits
//!
//! - Domain subjects and aliases only; the generic core is owned by
//!   `Substrate/Carrier`.

pub use ::Carrier::*;

/// Canonical closed-family macros re-exported for every Common/Element
/// closed family.
pub use ::Carrier::{

	Define_Closed_Enum,

	Define_Closed_Module,

	Define_Closed_Verb_Table,

	Define_Container_Kind,
};

/// Builds one domain Kind subject with the canonical slots, optional Columns
/// and optional body validation hook.
///
/// Forms: `Define_Notice_Kind!(Name, Label, Body)`, `Define_Notice_Kind!(Name,
/// Label, Body, ValidatePath)`, or `Define_Notice_Kind!(Name, Label, Body,
/// Columns = ["A", "B"], Validate = ValidatePath)`.
#[macro_export]
macro_rules! Define_Notice_Kind {

	($Name:ident, $Label:expr, $Body:ty, Columns = [$($Column:expr),* $(,)?] $(, Validate = $Validate:path)?) => {
		/// Container kind marker.
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub struct $Name;

		impl $crate::Notice::Kind for $Name {
			type Body = $Body;

			type Status = $crate::Notice::NoticeStatus::Enum;

			type Authority = String;

			type Rule = $crate::Notice::RuleFields;

			type Origin = $crate::Notice::OriginFields;

			type Measure = $crate::Notice::ContainerMeasure;

			type Context = $crate::Notice::ContextFields;

			type Link = $crate::Notice::LinkFields;

			type Ability = $crate::Notice::AbilityFields;

			type View = $crate::Notice::ViewFields;

			type Store = $crate::Notice::StoreFields;

			type Layout = $crate::Notice::LayoutFields;

			type Wire = $crate::Notice::WireFields;

			type Shape = $crate::Notice::ShapeFields;

			type Channel = $crate::Notice::Channel;

			type Facets = $crate::Notice::NoFacets;

			const Name:&'static str = $Label;

			fn Columns() -> &'static [&'static str] { &[$($Column),*] }

			$(fn Validate(Body:&Self::Body) -> Result<(), String> { $Validate(Body) })?
		}
	};

	($Name:ident, $Label:expr, $Body:ty $(, $Validate:path)?) => {
		$crate::Define_Notice_Kind!($Name, $Label, $Body, Columns = [] $(, Validate = $Validate)?);
	};
}

Define_Notice_Kind!(
	SurfaceKind,

	"SurfaceDescriptor",

	crate::Surface::Descriptor::Struct,

	crate::Surface::Validate::Descriptor
);

Define_Notice_Kind!(
	TypeShapeKind,

	"TypeShape",

	crate::Surface::TypeShape::Struct
);

Define_Notice_Kind!(GapKind, "Gap", crate::Surface::Gap::Row);

Define_Notice_Kind!(ProcessKind, "Process", crate::Surface::Process::Row);

Define_Notice_Kind!(
	CompositionKind,

	"Composition",

	crate::Surface::Knowledge::Row
);

Define_Notice_Kind!(KnowledgeKind, "Knowledge", crate::Surface::Knowledge::Row);

Define_Notice_Kind!(StateKind, "State", crate::Surface::Descriptor::Struct);

/// Effect kind parameterized by action and result types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectKind<Action, Result> {

	Marker: std::marker::PhantomData<fn() -> (Action, Result)>,
}

impl<Action, Result> Default for EffectKind<Action, Result> {

	fn default() -> Self { Self { Marker: std::marker::PhantomData } }
}

impl<Action: 'static, Result: 'static> Kind for EffectKind<Action, Result> {

	type Body = crate::Surface::Effect::Row;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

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

	const Name: &'static str = "Effect";
}

/// Every concrete domain type is a Container alias.
pub type SurfaceDescriptor = Notice<SurfaceKind>;

pub type TypeShape = Notice<TypeShapeKind>;

pub type Gap = Notice<GapKind>;

pub type Effect<Action, Result> = Notice<EffectKind<Action, Result>>;

pub type Process = Notice<ProcessKind>;

pub type Composition = Notice<CompositionKind>;

pub type Knowledge = Notice<KnowledgeKind>;

pub type State = Notice<StateKind>;

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Container_From_Body_Validates_Projects_And_Measures() {
		let Body = crate::Surface::Descriptor::Struct {
			ID: String::from("SurfaceDescriptor:x.y"),

			Kind: crate::Surface::Kind::Enum::MainThreadProtocol,

			Pattern: crate::Surface::Pattern::Enum::RequestResponse,

			Shape: String::from("x"),

			Member: String::from("y"),

			TypeSignature: String::from("x.y(): void"),

			Direction: String::from("ClientToHost"),

			Request: String::new(),

			Response: String::new(),

			Event: String::new(),

			Stream: String::new(),

			Handle: String::new(),

			Key: String::new(),

			Codec: String::from("Hosted::Boundary"),

			Owner: String::from("StockRenderer"),

			ReplyPolicy: String::from("Reply"),

			EffectPolicy: String::from("None"),

			Guard: String::from("OwnerGate"),

			SessionScope: String::from("Session"),

			Capability: String::new(),

			Tier: String::from("Stock"),

			Provenance: String::new(),

			Certificate: String::new(),

			Tests: String::new(),

			Family: String::new(),

			Source: String::new(),

			State: crate::Surface::State::Lifecycle::Enum::Described,

			Implementation: crate::Surface::State::Implementation::Enum::Stock,

			Verification: crate::Surface::State::Verification::Enum::Static,

			Weight: 1,

			Tile: String::new(),

			Match: String::new(),

			Provider: String::new(),

			RowState: String::new(),
		};

		let Row = SurfaceDescriptor::From_Body(
			String::from("SurfaceDescriptor:x.y"),

			Body,
		);

		assert!(Row.Validate().is_ok());

		assert_eq!(Row.Project().ID, "SurfaceDescriptor:x.y");

		assert!(Row.Describe().contains("SurfaceDescriptor:"));

		assert!(Row.Measure_Text().contains("container SurfaceDescriptor:"));
	}
}
