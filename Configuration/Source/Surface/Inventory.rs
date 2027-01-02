//! # Surface::Inventory: canonical Surface inventory collector projections
//!
//! ## Contract
//!
//! - `Row` is the canonical typed Surface inventory collector row (ID, Plane,
//!   Mechanism, Key, Method, Signature, Owner, Provider, Source, Status,
//!   Derivation); upstream collectors (Rest Store::Inventory::Surfaces::Surface) map onto
//!   this one row instead of declaring a parallel projection table.
//! - `InventoryKind: crate::Notice::Kind` binds `Body = Row`; `InventoryRow =
//!   Container<InventoryKind>` carries typed
//!   Status/Rule/Origin/Measure/Context/
//!   Link/Ability/View/Store/Layout/Wire/Shape/Channel/Facets slots derived
//!   from the row fields.
//! - `Rows` wraps collector rows as typed `Container<InventoryKind>` rows;
//!   `Descriptors` projects the same rows to typed `Notice::SurfaceDescriptor`
//!   (`Container<SurfaceKind>`) rows with every typed slot populated;
//!   `Facet_Rows` emits Compatibility `Facet` containers linked to each
//!   descriptor identity; `Facet_Links` returns the Contains `Link<Contains>`
//!   rows; `Graph` returns the canonical `ContainerGraph` of descriptors,
//!   facets and links.
//! - `MUST NOT` declare a second collector row, descriptor table, schema
//!   registry or parallel validation vocabulary; rows validate through the Kind
//!   hook.
//!
//! ## Limits
//!
//! - In-memory typed projection of collected rows; Store persistence and
//!   Maintain codegen remain with their owners.
/// One typed surface inventory collector row (the canonical projection input).
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Row {
	/// Stable collector row identity.
	pub ID: String,

	/// Owning plane (`RendererMain`, `Mountain`, ...).
	pub Plane: String,

	/// Collection mechanism (`registerChannel`, ...).
	pub Mechanism: String,

	/// Member key.
	pub Key: String,

	/// Member method (empty when not callable).
	pub Method: String,

	/// Normalized signature text.
	pub Signature: String,

	/// Owning plane/owner.
	pub Owner: String,

	/// Provider label (`Upstream`, `Native`, ...).
	pub Provider: String,

	/// Upstream/derived source path.
	pub Source: String,

	/// Collector status label.
	pub Status: String,

	/// Derivation label.
	pub Derivation: String,
}

impl Row {
	/// Validates the collector row identity.
	pub fn Validate(&self) -> Result<(), String> {
		if self.ID.trim().is_empty() {
			Err(String::from("surface inventory row needs an id"))
		} else {
			Ok(())
		}
	}
}

/// Schema subject for Surface inventory rows (one container per collected
/// surface).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InventoryKind;

impl Kind for InventoryKind {
	type Body = Row;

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

	type Facets = Facets;

	const Name: &'static str = "RestSurfaceInventory";

	fn Columns() -> &'static [&'static str] {
		&[
			"ID",
			"Plane",
			"Mechanism",
			"Key",
			"Method",
			"Signature",
			"Owner",
			"Provider",
			"Source",
			"Status",
			"Derivation",
		]
	}

	fn Validate(Body: &Self::Body) -> Result<(), String> { Body.Validate() }
}

/// Canonical typed container row for one Rest Surface inventory row.
pub type InventoryRow = Container<InventoryKind>;

/// Descriptor body type owned by the canonical `SurfaceKind` subject.
type SurfaceDescriptorBody = <SurfaceKind as Kind>::Body;

fn Status_Of(Row: &Row) -> NoticeStatus::Enum {
	match Row.Status.as_str() {
		"Verified" => NoticeStatus::Enum::Verified,

		"Implemented" => NoticeStatus::Enum::Implemented,

		"Owned" => NoticeStatus::Enum::Owned,

		"Declared" => NoticeStatus::Enum::Declared,

		"Disabled" => NoticeStatus::Enum::Disabled,

		"Missing" => NoticeStatus::Enum::Missing,

		"Stub" => NoticeStatus::Enum::Stub,

		"FallbackOnly" => NoticeStatus::Enum::FallbackOnly,

		_ => NoticeStatus::Enum::Described,
	}
}

fn Rule_Of(Row: &Row) -> RuleFields {
	RuleFields {
		Policy: String::from("OwnerGate"),

		Guard: String::from("OwnerGate"),

		Effect: String::from("None"),

		Reply: String::from("Reply"),

		Tier: String::from("Mountain"),

		Capability: String::from("SurfaceInventory"),
	}
}

fn Origin_Of(Row: &Row) -> OriginFields {
	OriginFields {
		Generator: format!("Rest.Fact.Surface@{}", Row.Derivation),

		Upstream_Version: String::new(),

		Upstream_Digest: String::new(),

		Certificate: String::from("Rest.Fact.Surface.Schema"),

		Source: Row.Source.clone(),
	}
}

fn Measure_Of(Row: &Row) -> ContainerMeasure {
	let _ = Row;

	ContainerMeasure {
		Unit: crate::Notice::ContainerUnit::One(),

		Count: crate::Notice::ContainerCount::New(1),

		Weight: crate::Notice::ContainerWeight::New(1),

		Coverage: crate::Notice::ContainerRatio::Coverage(
			crate::Notice::ContainerCount::New(1),
			crate::Notice::ContainerCount::New(1),
		),

		Fulfillment: crate::Notice::ContainerRatio::default(),

		Support_Score: crate::Notice::ContainerScore::New(
			0.0,
			crate::Notice::ContainerWeight::New(1),
		),

		Disabled: crate::Notice::ContainerCount::Zero(),
	}
}

fn Context_Of(Row: &Row) -> ContextFields {
	ContextFields {
		Session: String::from("Session"),

		Window: String::new(),

		Profile: String::new(),

		Variant: Row.Plane.clone(),

		Scope: String::from("Session"),
	}
}

fn Link_Of(Row: &Row) -> LinkFields {
	LinkFields {
		Source: Row.ID.clone(),

		Target: Row.Owner.clone(),

		Relation: String::from("MapsTo"),

		Label: Row.Key.clone(),

		Part_Of: String::new(),

		Contains: String::new(),

		Role: String::from("SurfaceMember"),

		Cardinality: String::from("One"),

		Order: 0,

		Weight: 1,
	}
}

fn Ability_Of(Row: &Row) -> AbilityFields {
	let _ = Row;

	AbilityFields {
		Capability: String::from("SurfaceInventory"),

		Tier: String::from("Mountain"),

		Gate: String::from("OwnerGate"),

		Authority: String::from("Rest"),
	}
}

fn View_Of(Row: &Row) -> ViewFields {
	ViewFields {
		Kind: String::from("SurfaceInventory"),

		Selector: Row.ID.clone(),

		Projection: Row.Mechanism.clone(),

		Owner: Row.Owner.clone(),
	}
}

fn Store_Of(Row: &Row) -> StoreFields {
	StoreFields {
		Owner: Row.Owner.clone(),

		Kind: String::from("Upstream"),

		Key: Row.ID.clone(),

		Shard: String::from("Rest.Fact.Surface"),

		Version: Row.Derivation.clone(),
	}
}

fn Layout_Of() -> LayoutFields {
	LayoutFields {
		Kind: String::from("Row"),

		Backing: String::from("Vec"),

		Cursor: String::from("Index"),

		Shard: String::from("Rest"),
	}
}

fn Wire_Of() -> WireFields {
	WireFields {
		Codec: String::from("Hosted::Boundary"),

		Transport: String::from("HostBoundaryIPC"),

		Direction: String::from("ClientToHost"),

		Framing: String::from("RequestResponse"),
	}
}

fn Shape_Of(Row: &Row) -> ShapeFields {
	ShapeFields {
		Name: Row.Key.clone(),

		Kind: Row.Mechanism.clone(),

		Signature: Row.Signature.clone(),

		Pattern: String::from("RequestResponse"),
	}
}

fn Channel_Of(ID: &str, Row: &Row) -> Channel {
	Channel {
		ChannelKind: ChannelKind::Enum::RequestResponse,

		ChannelID: ID.to_string(),

		Route: Row.Mechanism.clone(),

		Table: Row.Plane.clone(),

		Dispatch: Row.Key.clone(),

		Policy: String::from("Reply"),

		Filter: String::new(),

		Subscriber: Row.Owner.clone(),

		Direction: String::from("ClientToHost"),

		Scope: String::from("Session"),

		Correlation: ID.to_string(),

		Sequence: 0,

		Retention: String::new(),

		Backpressure: String::new(),

		Ack: String::new(),

		Reply: String::from("Result"),

		Wire: String::from("Hosted::Boundary"),

		Codec: String::from("Hosted::Boundary"),

		Event: String::new(),

		Message: String::new(),

		Priority: String::new(),

		Ordering: String::new(),

		Compression: String::new(),

		Transport_Hint: String::from("HostBoundaryIPC"),
	}
}

fn Compatibility_Facet(
	Subject: &str,

	Provider: &str,

	Status: &str,

	Source: &str,

	Provenance: &str,
) -> Facet {
	let Facet_ID = format!("{Subject}/Compatibility");

	Facet::From_Body(
		Facet_ID.clone(),
		FacetRow::Struct {
			ID: Facet_ID,
			Facet: NoticeFacet::Enum::Compatibility,
			Subject: Subject.to_string(),
			Name: String::from("Compatibility"),
			Value: format!("{Provider} {Status}"),
			Source: Source.to_string(),
			Provenance: Provenance.to_string(),
			Weight: 1,
		},
	)
}

fn Facets_Of(ID: &str, Row: &Row) -> Facets {
	let mut Collection = Facets::New();

	Collection.Insert(Compatibility_Facet(
		ID,
		&Row.Provider,
		&Row.Status,
		&Row.Source,
		&format!("Rest.Fact.Surface@{}", Row.Derivation),
	));

	Collection
}

/// Shared typed slot rows projected once per collector row.
struct RowSlots {
	Rule: RuleFields,

	Origin: OriginFields,

	Measure: ContainerMeasure,

	Context: ContextFields,

	Link: LinkFields,

	Ability: AbilityFields,

	View: ViewFields,

	Store: StoreFields,

	Layout: LayoutFields,

	Wire: WireFields,

	Shape: ShapeFields,
}

fn Slots_Of(Source_Row: &Row) -> RowSlots {
	RowSlots {
		Rule: Rule_Of(Source_Row),

		Origin: Origin_Of(Source_Row),

		Measure: Measure_Of(Source_Row),

		Context: Context_Of(Source_Row),

		Link: Link_Of(Source_Row),

		Ability: Ability_Of(Source_Row),

		View: View_Of(Source_Row),

		Store: Store_Of(Source_Row),

		Layout: Layout_Of(),

		Wire: Wire_Of(),

		Shape: Shape_Of(Source_Row),
	}
}

/// Projects one collector row into its typed inventory Container.
fn Inventory_Of(Source_Row: &Row, Slots: &RowSlots) -> InventoryRow {
	let ID = Source_Row.ID.clone();

	let mut Inventory = InventoryKind::Row_Of(ID.clone(), Source_Row.clone());

	Inventory.Status = Status_Of(Source_Row);

	Inventory.Authority = Source_Row.Owner.clone();

	Inventory.Rule = Slots.Rule.clone();

	Inventory.Origin = Slots.Origin.clone();

	Inventory.Measure = Slots.Measure.clone();

	Inventory.Context = Slots.Context.clone();

	Inventory.Link = Slots.Link.clone();

	Inventory.Ability = Slots.Ability.clone();

	Inventory.View = Slots.View.clone();

	Inventory.Store = Slots.Store.clone();

	Inventory.Layout = Slots.Layout.clone();

	Inventory.Wire = Slots.Wire.clone();

	Inventory.Shape = Slots.Shape.clone();

	Inventory.Channel = Channel_Of(&ID, Source_Row);

	Inventory.Facets = Facets_Of(&ID, Source_Row);

	Inventory
}

/// Projects one collector row into its typed SurfaceDescriptor Container.
fn Descriptor_Of(Source_Row: &Row, Slots: &RowSlots) -> SurfaceDescriptor {
	let Member = Source_Row.Key.clone();

	let Descriptor_ID =
		format!("SurfaceDescriptor/{}/{}", Source_Row.Plane, Member);

	let Body = SurfaceDescriptorBody {
		ID: Descriptor_ID.clone(),

		Kind: crate::Surface::Kind::Enum::HostBoundaryIPC,

		Pattern: crate::Surface::Pattern::Enum::RequestResponse,

		Shape: Source_Row.Mechanism.clone(),

		Member,

		TypeSignature: match Source_Row.Signature.trim().is_empty() {
			true => format!("{}({})", Source_Row.Key, Source_Row.Plane),

			false => Source_Row.Signature.clone(),
		},

		Direction: String::from("ClientToHost"),

		Request: Source_Row.Plane.clone(),

		Response: String::from("Result"),

		Event: String::new(),

		Stream: String::new(),

		Handle: String::new(),

		Key: Source_Row.ID.clone(),

		Codec: String::from("Hosted::Boundary"),

		Owner: Source_Row.Owner.clone(),

		ReplyPolicy: String::from("Reply"),

		EffectPolicy: String::from("None"),

		Guard: String::from("OwnerGate"),

		SessionScope: String::from("Session"),

		Capability: String::from("SurfaceInventory"),

		Tier: String::from("Mountain"),

		Provenance: format!("Rest.Fact.Surface@{}", Source_Row.Derivation),

		Certificate: String::from("Rest.Fact.Surface.Schema"),

		Tests: String::from("Element/Rest/Test/Fact/Surface"),

		Family: String::from("SurfaceInventory"),

		Source: Source_Row.Source.clone(),

		State: NoticeStatus::Enum::Described,

		Implementation: match Source_Row.Provider.as_str() {
			"Upstream" => crate::Surface::State::Implementation::Enum::Stock,

			"Native" => crate::Surface::State::Implementation::Enum::Native,

			_ => crate::Surface::State::Implementation::Enum::Bridge,
		},

		Verification: crate::Surface::State::Verification::Enum::Static,

		Weight: 1,

		Tile: String::new(),

		Match: String::new(),

		Provider: Source_Row.Provider.clone(),

		RowState: String::from("Descriptor"),
	};

	let mut Descriptor = SurfaceKind::Row_Of(Descriptor_ID.clone(), Body);

	Descriptor.Status = NoticeStatus::Enum::Described;

	Descriptor.Authority = Source_Row.Owner.clone();

	Descriptor.Rule = Slots.Rule.clone();

	Descriptor.Origin = Slots.Origin.clone();

	Descriptor.Measure = Slots.Measure.clone();

	Descriptor.Context = Slots.Context.clone();

	Descriptor.Link = Slots.Link.clone();

	Descriptor.Ability = Slots.Ability.clone();

	Descriptor.View = Slots.View.clone();

	Descriptor.Store = Slots.Store.clone();

	Descriptor.Layout = Slots.Layout.clone();

	Descriptor.Wire = Slots.Wire.clone();

	Descriptor.Shape = Slots.Shape.clone();

	Descriptor.Channel = Channel_Of(&Descriptor_ID, Source_Row);

	Descriptor
}

/// Wraps Rest Surface collector rows as typed `Container<InventoryKind>` rows.
#[must_use]
pub fn Rows(Rows: &[Row]) -> Vec<InventoryRow> {
	if Rows.is_empty() {
		return Vec::new();
	}

	Rows.iter()
		.map(|Source_Row| {
			let Slots = Slots_Of(Source_Row);

			Inventory_Of(Source_Row, &Slots)
		})
		.collect()
}

/// Projects Rest Surface collector rows directly to typed SurfaceDescriptor
/// containers.
#[must_use]
pub fn Descriptors(Rows: &[Row]) -> Vec<SurfaceDescriptor> {
	if Rows.is_empty() {
		return Vec::new();
	}

	Rows.iter()
		.map(|Source_Row| {
			let Slots = Slots_Of(Source_Row);

			Descriptor_Of(Source_Row, &Slots)
		})
		.collect()
}

/// Projects collector rows to typed inventory Containers and SurfaceDescriptor
/// Containers in one fused pass.
#[must_use]
pub fn Rows_And_Descriptors(
	Rows: &[Row],
) -> (Vec<InventoryRow>, Vec<SurfaceDescriptor>) {
	let mut Inventory = Vec::with_capacity(Rows.len());

	let mut Descriptors = Vec::with_capacity(Rows.len());

	for Source_Row in Rows {
		let Slots = Slots_Of(Source_Row);

		Inventory.push(Inventory_Of(Source_Row, &Slots));

		Descriptors.push(Descriptor_Of(Source_Row, &Slots));
	}

	(Inventory, Descriptors)
}

/// Projects one Compatibility Facet container per Surface collector row, linked
/// to its descriptor identity.
pub fn Facet_Rows(Rows: &[Row]) -> Vec<Facet> {
	Rows.iter()
		.map(|Source_Row| {
			let ID = format!(
				"SurfaceDescriptor/{}/{}",
				Source_Row.Plane, Source_Row.Key
			);

			Compatibility_Facet(
				&ID,
				&Source_Row.Provider,
				&Source_Row.Status,
				&Source_Row.Source,
				&format!("Rest.Fact.Surface@{}", Source_Row.Derivation),
			)
		})
		.collect()
}

/// Projects the Contains Link rows linking each SurfaceDescriptor to its
/// Compatibility Facet.
pub fn Facet_Links(Rows: &[Row]) -> Vec<Link<Contains>> {
	Rows.iter()
		.map(|Source_Row| {
			let ID = format!(
				"SurfaceDescriptor/{}/{}",
				Source_Row.Plane, Source_Row.Key
			);

			let Facet_ID = format!("{ID}/Compatibility");

			Link::<Contains>::New(ID, Facet_ID, String::from("Compatibility"))
		})
		.collect()
}

/// Projects the SurfaceDescriptor and Facet Containers plus their Contains
/// Links as one canonical ContainerGraph.
#[must_use]
pub fn Graph(Rows: &[Row]) -> ContainerGraph {
	let mut Containers = Vec::with_capacity(Rows.len() * 2);

	let mut Links = Vec::with_capacity(Rows.len());

	for Source_Row in Rows {
		let Member = Source_Row.Key.clone();

		let ID = format!("SurfaceDescriptor/{}/{}", Source_Row.Plane, Member);

		let Facet_ID = format!("{ID}/Compatibility");

		Containers.push(ContainerRef::Resolved(
			ID.clone(),
			String::from("SurfaceDescriptor"),
		));

		Containers.push(ContainerRef::Resolved(
			Facet_ID.clone(),
			String::from("Facet"),
		));

		Links.push(
			Link::<Contains>::New(ID, Facet_ID, String::from("Compatibility"))
				.Body,
		);
	}

	ContainerGraph { Containers, Links }
}

use crate::Notice::{
	AbilityFields,
	Channel,
	ChannelKind,
	Container,
	ContainerGraph,
	ContainerMeasure,
	ContainerRef,
	ContainerRow,
	Contains,
	ContextFields,
	Facet,
	FacetRow,
	Facets,
	Kind,
	LayoutFields,
	Link,
	LinkFields,
	NoticeFacet,
	NoticeStatus,
	OriginFields,
	RuleFields,
	ShapeFields,
	StoreFields,
	SurfaceDescriptor,
	SurfaceKind,
	ViewFields,
	WireFields,
};
