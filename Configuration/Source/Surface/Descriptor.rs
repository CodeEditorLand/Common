//! # Surface::Descriptor: the SurfaceDescriptorRow / SurfaceUnit / FunctionalityUnit data row and gap seed
//!
//! ## Contract
//!
//! - `Struct` is the canonical `SurfaceKind` body row (`Notice<SurfaceKind>` body);
//!   `SurfaceDescriptor = Notice<SurfaceKind>` lives in `crate::Notice` and is
//!   re-exported at the `Surface` root. `SurfaceDescriptorRow`/`SurfaceUnit`/
//!   `FunctionalityUnit` alias the body row.
//! - `Seed` carries the identity, owner, provenance, source, weight and optional
//!   type/policy overrides of one typed surface member; `Row::<P>(Seed)` derives
//!   one validated descriptor row for pattern `P` in the gap state
//!   `Declared`/`Missing`/`None`, filling empty policy/type fields from the
//!   pattern (no hand-maintained table) and refusing invalid rows through
//!   `Surface::Validate::Descriptor`.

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

// --- Gap seed: express one capability gap as a validated descriptor row ---
//
// ## Contract
//
// - `Seed` carries the identity, owner, provenance, source, weight and optional
//   type/policy overrides of one typed surface member.
// - `Row::<P: SurfacePattern>(Seed)` returns one `SurfaceDescriptorRow` row for
//   pattern `P` in the gap state `Declared` / `Missing` / `None`; empty policy,
//   direction, scope and type fields are derived from the pattern, never from a
//   hand-maintained table.
// - `MUST` validate through `Surface::Validate::Descriptor` and refuse an invalid
//   row (empty owner, bad id, zero weight, local-only codec/reply, ...) as
//   `Err(String)`.
//
// ## Limits
//
// - Constructs one row from caller-supplied facts; deriving rows from upstream
//   VS Code facts is `DeriveTransport`/`CodegenTransport` work.

/// Minimal input to express one typed surface member as a gap descriptor row.
#[derive(Debug, Clone)]
pub struct Seed {
	/// Surface kind taxonomy value.
	pub Kind: crate::Surface::Kind::Enum,

	/// Family/shape that owns the member.
	pub Shape: String,

	/// Member name within the shape.
	pub Member: String,

	/// TypeScript/contract type signature.
	pub TypeSignature: String,

	/// Owning plane (`StockRenderer`, `Mountain`, `Node`, `External`, `Maintain`, `Rest`).
	pub Owner: String,

	/// Measurement family.
	pub Family: String,

	/// Upstream fact table or derivation producer the row is derived from.
	pub Source: String,

	/// Generator/owner id and upstream version/digest.
	pub Provenance: String,

	/// Portable weight (complexity x usage x risk).
	pub Weight: u32,

	/// Capability label from `FeatureCore`.
	pub Capability: String,

	/// Build tier (`Mountain`, `Node`, `Stock`).
	pub Tier: String,

	/// Codec identity; empty defaults from the pattern.
	pub Codec: String,

	/// Reply policy; empty defaults from the pattern.
	pub ReplyPolicy: String,

	/// Effect policy; empty defaults from the pattern.
	pub EffectPolicy: String,

	/// Guard; empty defaults to `OwnerGate`.
	pub Guard: String,

	/// Session scope; empty defaults from the pattern.
	pub SessionScope: String,

	/// Direction; empty defaults from the pattern.
	pub Direction: String,

	/// Request type; empty defaults to `None`.
	pub Request: String,

	/// Response type; empty defaults to `None`.
	pub Response: String,

	/// Event type; empty defaults to `None`.
	pub Event: String,

	/// Stream item type; empty defaults to `None`.
	pub Stream: String,

	/// Handle type; empty defaults to `None`.
	pub Handle: String,

	/// Key type; empty defaults to `None`.
	pub Key: String,

	/// Certificate/conformance identity; empty defaults to `Pending`.
	pub Certificate: String,

	/// Test/conformance anchor; empty defaults to `Pending`.
	pub Tests: String,
}

impl Seed {
	/// Builds a seed with the required identity, owner, provenance, source and
	/// weight; every policy/type field starts empty and is derived from the
	/// pattern by `Row`.
	#[allow(clippy::too_many_arguments)]
	pub fn New(
		Kind: crate::Surface::Kind::Enum,
		Shape: &str,
		Member: &str,
		TypeSignature: &str,
		Owner: &str,
		Family: &str,
		Source: &str,
		Provenance: &str,
		Weight: u32,
	) -> Self {
		Self {
			Kind,
			Shape: Shape.to_string(),
			Member: Member.to_string(),
			TypeSignature: TypeSignature.to_string(),
			Owner: Owner.to_string(),
			Family: Family.to_string(),
			Source: Source.to_string(),
			Provenance: Provenance.to_string(),
			Weight,
			Capability: String::new(),
			Tier: String::new(),
			Codec: String::new(),
			ReplyPolicy: String::new(),
			EffectPolicy: String::new(),
			Guard: String::new(),
			SessionScope: String::new(),
			Direction: String::new(),
			Request: String::new(),
			Response: String::new(),
			Event: String::new(),
			Stream: String::new(),
			Handle: String::new(),
			Key: String::new(),
			Certificate: String::new(),
			Tests: String::new(),
		}
	}
}

/// Expresses one capability gap as a descriptor row for pattern `P`.
///
/// The row starts in the gap state `Declared` / `Missing` / `None` and is
/// validated by `Surface::Validate::Descriptor`; pattern-derived defaults fill
/// empty codec, reply, scope, direction and type fields so a caller supplies
/// only the identity, owner, provenance, source and weight (plus any explicit
/// policy/type override).
///
/// # Errors
///
/// Returns the shared descriptor validation refusal when the row is invalid.
pub fn Row<P: SurfacePattern>(
	Seed: Seed,
) -> Result<SurfaceDescriptorRow, String> {
	let Pattern = P::Pattern;

	let Local = Pattern == PatternEnum::LocalOnly || Pattern == PatternEnum::Derivation;

	let Codec = match Seed.Codec.trim().is_empty() {
		true => match Pattern.Has_Transport() {
			true => String::from("Hosted::Boundary"),

			false => String::from("None"),
		},

		false => Seed.Codec.clone(),
	};

	let ReplyPolicy = match Seed.ReplyPolicy.trim().is_empty() {
		true => match Pattern {
			PatternEnum::LocalOnly | PatternEnum::Derivation => String::from("None"),

			PatternEnum::Notification
			| PatternEnum::Event
			| PatternEnum::Stream
			| PatternEnum::Callback
			| PatternEnum::WebviewMessage => String::from("NoReply"),

			_ => String::from("Reply"),
		},

		false => Seed.ReplyPolicy.clone(),
	};

	let SessionScope = match Seed.SessionScope.trim().is_empty() {
		true => match Local {
			true => String::from("Stateless"),

			false => String::from("Session"),
		},

		false => Seed.SessionScope.clone(),
	};

	let Direction = match Seed.Direction.trim().is_empty() {
		true => match Local {
			true => String::from("Local"),

			false => String::from("ClientToHost"),
		},

		false => Seed.Direction.clone(),
	};

	let Guard = match Seed.Guard.trim().is_empty() {
		true => String::from("OwnerGate"),

		false => Seed.Guard.clone(),
	};

	let EffectPolicy = match Seed.EffectPolicy.trim().is_empty() {
		true => String::from("None"),

		false => Seed.EffectPolicy.clone(),
	};

	let Certificate = match Seed.Certificate.trim().is_empty() {
		true => String::from("Pending"),

		false => Seed.Certificate.clone(),
	};

	let Tests = match Seed.Tests.trim().is_empty() {
		true => String::from("Pending"),

		false => Seed.Tests.clone(),
	};

	let Request = Default_Type(&Seed.Request);

	let Response = Default_Type(&Seed.Response);

	let Event = Default_Type(&Seed.Event);

	let Stream = Default_Type(&Seed.Stream);

	let Handle = Default_Type(&Seed.Handle);

	let Key = Default_Type(&Seed.Key);

	let Row = SurfaceDescriptorRow {
		ID: Validate::Key(Seed.Kind, &Seed.Shape, &Seed.Member),
		Kind: Seed.Kind,
		Pattern,
		Shape: Seed.Shape,
		Member: Seed.Member,
		TypeSignature: Seed.TypeSignature,
		Direction,
		Request,
		Response,
		Event,
		Stream,
		Handle,
		Key,
		Codec,
		Owner: Seed.Owner,
		ReplyPolicy,
		EffectPolicy,
		Guard,
		SessionScope,
		Capability: Seed.Capability,
		Tier: Seed.Tier,
		Provenance: Seed.Provenance,
		Certificate,
		Tests,
		Family: Seed.Family,
		Source: Seed.Source,
		State: Lifecycle::Enum::Declared,
		Implementation: Implementation::Enum::Missing,
		Verification: Verification::Enum::None,
		Weight: Seed.Weight,
		Tile: String::new(),
		Match: String::new(),
		Provider: "DefaultProvider".to_string(),
		RowState: "Descriptor".to_string(),
	};

	Validate::Descriptor(&Row)?;

	Ok(Row)
}

/// Empty type text defaults to `None`.
fn Default_Type(Value: &str) -> String {
	match Value.trim().is_empty() {
		true => String::from("None"),

		false => Value.to_string(),
	}
}

use crate::Surface::Pattern::Enum as PatternEnum;
use crate::Surface::Pattern::SurfacePattern;
use crate::Surface::{Implementation, Lifecycle, SurfaceDescriptorRow, Validate, Verification};

