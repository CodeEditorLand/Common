//! # Surface::Descriptor: the SurfaceDescriptorRow / SurfaceUnit / FunctionalityUnit data row

/// One typed surface member row: the identity/completeness denominator and the
/// Verified Contract Unit state.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Typed address `<SurfaceKind>:<Shape>.<Member>`.
	pub ID:String,

	/// Surface kind taxonomy value.
	pub Kind:super::Kind::Enum,

	/// Pattern the member follows.
	pub Pattern:super::Pattern::Enum,

	/// Family/shape that owns the member (protocol shape, channel prefix, family slug, surface name).
	pub Shape:String,

	/// Member name within the shape.
	pub Member:String,

	/// TypeScript/contract type signature (request/response/event/stream/handle/key/value).
	pub TypeSignature:String,

	/// Direction (`ClientToHost`, `HostToClient`, `Bidirectional`, `Local`).
	pub Direction:String,

	/// Request type.
	pub Request:String,

	/// Response type.
	pub Response:String,

	/// Event type.
	pub Event:String,

	/// Stream item type.
	pub Stream:String,

	/// Handle type.
	pub Handle:String,

	/// Key type.
	pub Key:String,

	/// Codec identity (`Hosted::Boundary`/`Contract::CrossLanguage`/wire codec or `None`).
	pub Codec:String,

	/// Owning plane (`StockRenderer`, `Mountain`, `Node`, `External`, `Maintain`, `Rest`).
	pub Owner:String,

	/// Reply policy (`AwaitRenderer`, `Reply`, `NoReply`, `RefuseNoRenderer`, `None`).
	pub ReplyPolicy:String,

	/// Effect policy (`EffectClaims` row, `EffectLedger`, `None`).
	pub EffectPolicy:String,

	/// Guard (`OwnerGate`, `RendererCanReply`, `Tier`, `None`).
	pub Guard:String,

	/// Session scope (`Session`, `Window`, `Global`, `Stateless`).
	pub SessionScope:String,

	/// Capability/tier label from `FeatureCore`.
	pub Capability:String,

	/// Build tier (`Mountain`, `Node`, `Stock`).
	pub Tier:String,

	/// Provenance (generator/owner id and upstream version/digest).
	pub Provenance:String,

	/// Certificate/conformance identity.
	pub Certificate:String,

	/// Test/conformance anchor.
	pub Tests:String,

	/// Measurement family used for counting and aggregation.
	pub Family:String,

	/// Source fact/table the row was derived from.
	pub Source:String,

	/// Verified Contract Unit lifecycle state.
	pub State:super::State::Lifecycle::Enum,

	/// Verified Contract Unit implementation kind.
	pub Implementation:super::State::Implementation::Enum,

	/// Verified Contract Unit verification level.
	pub Verification:super::State::Verification::Enum,

	/// Portable weight (complexity x usage x risk from upstream facts/FeatureCore).
	pub Weight:u32,

	/// Dispatch tile id (surface tile policy).
	pub Tile:String,

	/// Dispatch match kind (surface match policy).
	pub Match:String,

	/// Dispatch provider (`Native`, `Passthrough`, `Relay`, `Discard`, `DefaultProvider`).
	pub Provider:String,

	/// Surface row state (`ProductTile`, `Override`, `Native`, `Descriptor`).
	pub RowState:String,
}

/// Compatibility row alias: `SurfaceDescriptor` inside the Descriptor module.
pub type SurfaceDescriptor = Struct;

impl Struct {
	/// The canonical typed address `<SurfaceKind>:<Shape>.<Member>`.
	pub fn Key(&self) -> String {
		format!("{}:{}.{}", self.Kind.As_Str(), self.Shape, self.Member)
	}

	/// Whether this row is a local-only surface with no transport.
	pub fn Is_Local_Only(&self) -> bool {
		self.Kind.Is_Local_Only() || self.Pattern == super::Pattern::Enum::LocalOnly
	}
}
