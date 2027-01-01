//! # Surface::TypeShape::Fact: shape facts, the fact catalog and version overlays
//!
//! ## Contract
//!
//! - ShapeCategory::Enum is the closed family of shape sources: Declaration,
//!   Protocol, Command, ContextKey, Provider, Object, Contribution, Wire,
//!   Event, State, Effect, Handle, Derivation, BuildProfile, Version and
//!   SurfaceBoundary.
//! - Each fact row is typed (DeclarationFact, ProtocolShapeFact, CommandFact,
//!   ContextKeyFact, ProviderFact, ObjectFact, ContributionFact, WireFact,
//!   EventFact, StateFact, EffectFact, HandleFact, DerivationFact,
//!   BuildProfileShapeFact, VersionShapeFact) and wrapped in the closed
//!   ShapeFact::Enum; the Surface variant carries a canonical
//!   Common::Surface::Descriptor::Struct row unchanged.
//! - ShapeMapping maps every fact to NodeKind, RelationKind, Pattern,
//!   SurfaceKind, Owner, ReplyPolicy, EffectPolicy, Guard, SessionScope,
//!   Direction, Capability, Tier, Provenance, Measurement family and Weight.
//! - ShapeFactCatalog owns the fact rows and provides Extract::* constructors
//!   from typed upstream rows, ShapeDiff::Diff and
//!   CompatibilityOverlay::Overlay for old/new VS Code versions; no untyped
//!   property bag exists.
//! - MUST stay pure in-memory data: upstream extraction (Rest) and generated
//!   projections (Maintain) feed these typed rows; redb publishing remains with
//!   Store::Derived and the owning derivations.
//!
//! ## Limits
//!
//! - In-memory catalog only; it does not read files or the store.

// Closed family of shape sources.
Carrier::Define_Closed_Module!(
	ShapeCategory,
	Declaration,
	Protocol,
	Command,
	ContextKey,
	Provider,
	Object,
	Contribution,
	Wire,
	Event,
	State,
	Effect,
	Handle,
	Derivation,
	BuildProfile,
	Version,
	SurfaceBoundary
);

impl ShapeCategory::Enum {
	/// The default surface kind of the category.
	pub const fn Surface_Kind(self) -> crate::Surface::Kind::Enum {
		use crate::Surface::Kind::Enum as Kind;

		match self {
			Self::Declaration => Kind::BuildDerivation,

			Self::Protocol => Kind::MainThreadProtocol,

			Self::Command => Kind::Contribution,

			Self::ContextKey => Kind::Contribution,

			Self::Provider => Kind::Provider,

			Self::Object => Kind::ObjectHandle,

			Self::Contribution => Kind::Contribution,

			Self::Wire => Kind::HostBoundaryIPC,

			Self::Event => Kind::MainThreadProtocol,

			Self::State => Kind::State,

			Self::Effect => Kind::Effect,

			Self::Handle => Kind::ObjectHandle,

			Self::Derivation => Kind::BuildDerivation,

			Self::BuildProfile => Kind::BuildDerivation,

			Self::Version => Kind::BuildDerivation,

			Self::SurfaceBoundary => Kind::WorkbenchService,
		}
	}

	/// The default pattern of the category.
	pub const fn Pattern(self) -> crate::Surface::Pattern::Enum {
		use crate::Surface::Pattern::Enum as Pattern;

		match self {
			Self::Declaration => Pattern::LocalOnly,

			Self::Protocol => Pattern::RequestResponse,

			Self::Command => Pattern::Command,

			Self::ContextKey => Pattern::LocalOnly,

			Self::Provider => Pattern::ProviderRegistration,

			Self::Object => Pattern::ObjectHandle,

			Self::Contribution => Pattern::Command,

			Self::Wire => Pattern::RequestResponse,

			Self::Event => Pattern::Event,

			Self::State => Pattern::StateSnapshot,

			Self::Effect => Pattern::Effect,

			Self::Handle => Pattern::ObjectHandle,

			Self::Derivation => Pattern::Derivation,

			Self::BuildProfile => Pattern::LocalOnly,

			Self::Version => Pattern::LocalOnly,

			Self::SurfaceBoundary => Pattern::LocalOnly,
		}
	}

	/// The default universal node kind of the category.
	pub const fn Node_Kind(self) -> crate::Notice::NodeKind::Enum {
		use crate::Notice::NodeKind::Enum as Node;

		match self {
			Self::Declaration => Node::Type,

			Self::Protocol => Node::Operation,

			Self::Command => Node::Operation,

			Self::ContextKey => Node::State,

			Self::Provider => Node::Operation,

			Self::Object => Node::State,

			Self::Contribution => Node::Operation,

			Self::Wire => Node::Operation,

			Self::Event => Node::Operation,

			Self::State => Node::State,

			Self::Effect => Node::Effect,

			Self::Handle => Node::State,

			Self::Derivation => Node::Derivation,

			Self::BuildProfile => Node::Profile,

			Self::Version => Node::Version,

			Self::SurfaceBoundary => Node::SurfaceBoundary,
		}
	}

	/// The default universal relation of the category.
	pub const fn Relation_Kind(self) -> crate::Notice::RelationKind::Enum {
		use crate::Notice::RelationKind::Enum as Relation;

		match self {
			Self::Declaration => Relation::Contains,

			Self::Protocol => Relation::Routes,

			Self::Command => Relation::Routes,

			Self::ContextKey => Relation::Contains,

			Self::Provider => Relation::Implements,

			Self::Object => Relation::Owns,

			Self::Contribution => Relation::Routes,

			Self::Wire => Relation::Encodes,

			Self::Event => Relation::Routes,

			Self::State => Relation::Profiles,

			Self::Effect => Relation::Measures,

			Self::Handle => Relation::Owns,

			Self::Derivation => Relation::Derives,

			Self::BuildProfile => Relation::Profiles,

			Self::Version => Relation::Versions,

			Self::SurfaceBoundary => Relation::Owns,
		}
	}

	/// Whether the category belongs to the upstream VS Code declaration and
	/// contribution fact families.
	pub const fn Is_Upstream_Shape(self) -> bool {
		!matches!(self, Self::SurfaceBoundary)
	}
}

/// One declared TypeScript shape fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationFact {
	/// Stable identity (namespace + name).
	pub ID: String,

	/// Declared name.
	pub Name: String,

	/// Declaration kind.
	pub Kind: super::DeclarationKind::Enum,

	/// Normalized type shape.
	pub Type: super::TypeShape,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One MainThread protocol method shape fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProtocolMethodFact {
	/// Shape interface name.
	pub Shape: String,

	/// Method name ($...).
	pub Method: String,

	/// Normalized signature.
	pub Type: super::TypeSignature,

	/// Whether the method is an event callback ($on*).
	pub Event: bool,

	/// Whether the method is a registration callback ($register*).
	pub Register: bool,
}

/// One MainThread protocol shape fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProtocolShapeFact {
	/// Stable identity (Shape).
	pub ID: String,

	/// Shape interface name.
	pub Shape: String,

	/// Backing channel name.
	pub Channel: String,

	/// Methods of the shape.
	pub Methods: Vec<ProtocolMethodFact>,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One command contribution fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CommandFact {
	/// Stable identity (command id).
	pub ID: String,

	/// Command id.
	pub Command: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One context-key fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ContextKeyFact {
	/// Stable identity (context key).
	pub ID: String,

	/// Context key.
	pub Key: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One provider registration fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProviderFact {
	/// Stable identity.
	pub ID: String,

	/// Provider name.
	pub Name: String,

	/// Pattern of the provider surface.
	pub Pattern: crate::Surface::Pattern::Enum,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One per-object handle fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ObjectFact {
	/// Stable identity.
	pub ID: String,

	/// Object family name.
	pub Name: String,

	/// Handle type text.
	pub Handle: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One contribution fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ContributionFact {
	/// Stable identity.
	pub ID: String,

	/// Contribution kind (commands, menus, keybindings, ...).
	pub Contribution_Kind: String,

	/// Contribution name.
	pub Name: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One wire/channel fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WireFact {
	/// Stable identity (wire name).
	pub ID: String,

	/// Wire name.
	pub Wire: String,

	/// Channel name.
	pub Channel: String,

	/// Pattern of the wire.
	pub Pattern: crate::Surface::Pattern::Enum,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One event fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EventFact {
	/// Stable identity.
	pub ID: String,

	/// Event name.
	pub Name: String,

	/// Payload type text.
	pub Payload: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One durable-state fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StateFact {
	/// Stable identity.
	pub ID: String,

	/// State name.
	pub Name: String,

	/// State key type text.
	pub Key: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One effect fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EffectFact {
	/// Stable identity.
	pub ID: String,

	/// Effect name.
	pub Name: String,

	/// Effect policy label.
	pub Effect_Policy: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One handle fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HandleFact {
	/// Stable identity.
	pub ID: String,

	/// Handle family name.
	pub Name: String,

	/// Handle type text.
	pub Handle: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One compile-time derivation fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DerivationFact {
	/// Stable identity.
	pub ID: String,

	/// Derivation name.
	pub Name: String,

	/// Owning generator id.
	pub Generator: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One build-profile shape fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BuildProfileShapeFact {
	/// Stable identity (profile name).
	pub ID: String,

	/// Profile name.
	pub Profile: String,

	/// Build tier label.
	pub Tier: String,

	/// Capability label.
	pub Capability: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One VS Code version shape fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VersionShapeFact {
	/// Stable identity (version).
	pub ID: String,

	/// Upstream VS Code version.
	pub Version: String,

	/// Upstream fact digest.
	pub Digest: String,

	/// Upstream fact source.
	pub Source: String,

	/// Generator/owner provenance.
	pub Provenance: String,

	/// Portable weight.
	pub Weight: u32,
}

/// One shape fact of any closed category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShapeFact {
	Declaration(DeclarationFact),

	Protocol(ProtocolShapeFact),

	Command(CommandFact),

	ContextKey(ContextKeyFact),

	Provider(ProviderFact),

	Object(ObjectFact),

	Contribution(ContributionFact),

	Wire(WireFact),

	Event(EventFact),

	State(StateFact),

	Effect(EffectFact),

	Handle(HandleFact),

	Derivation(DerivationFact),

	BuildProfile(BuildProfileShapeFact),

	Version(VersionShapeFact),

	Surface(crate::Surface::Descriptor::Struct),
}

impl ShapeFact {
	/// The closed category of this fact.
	pub fn Category(&self) -> ShapeCategory::Enum {
		match self {
			ShapeFact::Declaration(_) => ShapeCategory::Enum::Declaration,

			ShapeFact::Protocol(_) => ShapeCategory::Enum::Protocol,

			ShapeFact::Command(_) => ShapeCategory::Enum::Command,

			ShapeFact::ContextKey(_) => ShapeCategory::Enum::ContextKey,

			ShapeFact::Provider(_) => ShapeCategory::Enum::Provider,

			ShapeFact::Object(_) => ShapeCategory::Enum::Object,

			ShapeFact::Contribution(_) => ShapeCategory::Enum::Contribution,

			ShapeFact::Wire(_) => ShapeCategory::Enum::Wire,

			ShapeFact::Event(_) => ShapeCategory::Enum::Event,

			ShapeFact::State(_) => ShapeCategory::Enum::State,

			ShapeFact::Effect(_) => ShapeCategory::Enum::Effect,

			ShapeFact::Handle(_) => ShapeCategory::Enum::Handle,

			ShapeFact::Derivation(_) => ShapeCategory::Enum::Derivation,

			ShapeFact::BuildProfile(_) => ShapeCategory::Enum::BuildProfile,

			ShapeFact::Version(_) => ShapeCategory::Enum::Version,

			ShapeFact::Surface(_) => ShapeCategory::Enum::SurfaceBoundary,
		}
	}

	/// Stable identity of this fact.
	pub fn ID(&self) -> String {
		match self {
			ShapeFact::Declaration(Each) => Each.ID.clone(),

			ShapeFact::Protocol(Each) => Each.ID.clone(),

			ShapeFact::Command(Each) => Each.ID.clone(),

			ShapeFact::ContextKey(Each) => Each.ID.clone(),

			ShapeFact::Provider(Each) => Each.ID.clone(),

			ShapeFact::Object(Each) => Each.ID.clone(),

			ShapeFact::Contribution(Each) => Each.ID.clone(),

			ShapeFact::Wire(Each) => Each.ID.clone(),

			ShapeFact::Event(Each) => Each.ID.clone(),

			ShapeFact::State(Each) => Each.ID.clone(),

			ShapeFact::Effect(Each) => Each.ID.clone(),

			ShapeFact::Handle(Each) => Each.ID.clone(),

			ShapeFact::Derivation(Each) => Each.ID.clone(),

			ShapeFact::BuildProfile(Each) => Each.ID.clone(),

			ShapeFact::Version(Each) => Each.ID.clone(),

			ShapeFact::Surface(Each) => Each.ID.clone(),
		}
	}

	/// Human name of this fact.
	pub fn Name(&self) -> String {
		match self {
			ShapeFact::Declaration(Each) => Each.Name.clone(),

			ShapeFact::Protocol(Each) => Each.Shape.clone(),

			ShapeFact::Command(Each) => Each.Command.clone(),

			ShapeFact::ContextKey(Each) => Each.Key.clone(),

			ShapeFact::Provider(Each) => Each.Name.clone(),

			ShapeFact::Object(Each) => Each.Name.clone(),

			ShapeFact::Contribution(Each) => Each.Name.clone(),

			ShapeFact::Wire(Each) => Each.Wire.clone(),

			ShapeFact::Event(Each) => Each.Name.clone(),

			ShapeFact::State(Each) => Each.Name.clone(),

			ShapeFact::Effect(Each) => Each.Name.clone(),

			ShapeFact::Handle(Each) => Each.Name.clone(),

			ShapeFact::Derivation(Each) => Each.Name.clone(),

			ShapeFact::BuildProfile(Each) => Each.Profile.clone(),

			ShapeFact::Version(Each) => Each.Version.clone(),

			ShapeFact::Surface(Each) => Each.Member.clone(),
		}
	}

	/// Normalized type signature text of this fact.
	pub fn Signature(&self) -> String {
		match self {
			ShapeFact::Declaration(Each) => {
				Each.Type.Body.Signature.Text.clone()
			},

			ShapeFact::Protocol(Each) => {
				Each.Methods
					.first()
					.map(|Each| Each.Type.Text.clone())
					.unwrap_or_default()
			},

			ShapeFact::Command(Each) => format!("command {}", Each.Command),

			ShapeFact::ContextKey(Each) => format!("contextKey {}", Each.Key),

			ShapeFact::Provider(Each) => {
				format!("provider {}: {}", Each.Name, Each.Pattern.As_Str())
			},

			ShapeFact::Object(Each) => {
				format!("object {}: {}", Each.Name, Each.Handle)
			},

			ShapeFact::Contribution(Each) => {
				format!("{}: {}", Each.Contribution_Kind, Each.Name)
			},

			ShapeFact::Wire(Each) => {
				format!("wire {}: {}", Each.Wire, Each.Pattern.As_Str())
			},

			ShapeFact::Event(Each) => {
				format!("event {}: {}", Each.Name, Each.Payload)
			},

			ShapeFact::State(Each) => {
				format!("state {}: {}", Each.Name, Each.Key)
			},

			ShapeFact::Effect(Each) => {
				format!("effect {}: {}", Each.Name, Each.Effect_Policy)
			},

			ShapeFact::Handle(Each) => {
				format!("handle {}: {}", Each.Name, Each.Handle)
			},

			ShapeFact::Derivation(Each) => {
				format!("derivation {}: {}", Each.Name, Each.Generator)
			},

			ShapeFact::BuildProfile(Each) => {
				format!(
					"profile {}: {} {}",
					Each.Profile, Each.Tier, Each.Capability
				)
			},

			ShapeFact::Version(Each) => {
				format!("version {}@{}", Each.Version, Each.Digest)
			},

			ShapeFact::Surface(Each) => Each.TypeSignature.clone(),
		}
	}

	/// Upstream fact source of this fact.
	pub fn Source(&self) -> String {
		match self {
			ShapeFact::Declaration(Each) => Each.Source.clone(),

			ShapeFact::Protocol(Each) => Each.Source.clone(),

			ShapeFact::Command(Each) => Each.Source.clone(),

			ShapeFact::ContextKey(Each) => Each.Source.clone(),

			ShapeFact::Provider(Each) => Each.Source.clone(),

			ShapeFact::Object(Each) => Each.Source.clone(),

			ShapeFact::Contribution(Each) => Each.Source.clone(),

			ShapeFact::Wire(Each) => Each.Source.clone(),

			ShapeFact::Event(Each) => Each.Source.clone(),

			ShapeFact::State(Each) => Each.Source.clone(),

			ShapeFact::Effect(Each) => Each.Source.clone(),

			ShapeFact::Handle(Each) => Each.Source.clone(),

			ShapeFact::Derivation(Each) => Each.Source.clone(),

			ShapeFact::BuildProfile(Each) => Each.Source.clone(),

			ShapeFact::Version(Each) => Each.Source.clone(),

			ShapeFact::Surface(Each) => Each.Source.clone(),
		}
	}

	/// Provenance of this fact.
	pub fn Provenance(&self) -> String {
		match self {
			ShapeFact::Declaration(Each) => Each.Provenance.clone(),

			ShapeFact::Protocol(Each) => Each.Provenance.clone(),

			ShapeFact::Command(Each) => Each.Provenance.clone(),

			ShapeFact::ContextKey(Each) => Each.Provenance.clone(),

			ShapeFact::Provider(Each) => Each.Provenance.clone(),

			ShapeFact::Object(Each) => Each.Provenance.clone(),

			ShapeFact::Contribution(Each) => Each.Provenance.clone(),

			ShapeFact::Wire(Each) => Each.Provenance.clone(),

			ShapeFact::Event(Each) => Each.Provenance.clone(),

			ShapeFact::State(Each) => Each.Provenance.clone(),

			ShapeFact::Effect(Each) => Each.Provenance.clone(),

			ShapeFact::Handle(Each) => Each.Provenance.clone(),

			ShapeFact::Derivation(Each) => Each.Provenance.clone(),

			ShapeFact::BuildProfile(Each) => Each.Provenance.clone(),

			ShapeFact::Version(Each) => Each.Provenance.clone(),

			ShapeFact::Surface(Each) => Each.Provenance.clone(),
		}
	}

	/// Portable weight of this fact.
	pub fn Weight(&self) -> u32 {
		match self {
			ShapeFact::Declaration(Each) => Each.Weight,

			ShapeFact::Protocol(Each) => Each.Weight,

			ShapeFact::Command(Each) => Each.Weight,

			ShapeFact::ContextKey(Each) => Each.Weight,

			ShapeFact::Provider(Each) => Each.Weight,

			ShapeFact::Object(Each) => Each.Weight,

			ShapeFact::Contribution(Each) => Each.Weight,

			ShapeFact::Wire(Each) => Each.Weight,

			ShapeFact::Event(Each) => Each.Weight,

			ShapeFact::State(Each) => Each.Weight,

			ShapeFact::Effect(Each) => Each.Weight,

			ShapeFact::Handle(Each) => Each.Weight,

			ShapeFact::Derivation(Each) => Each.Weight,

			ShapeFact::BuildProfile(Each) => Each.Weight,

			ShapeFact::Version(Each) => Each.Weight,

			ShapeFact::Surface(Each) => Each.Weight,
		}
	}
}

/// One shape-to-universal-primitive mapping row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShapeMapping {
	/// Universal graph node kind.
	pub NodeKind: crate::Notice::NodeKind::Enum,

	/// Universal graph relation.
	pub RelationKind: crate::Notice::RelationKind::Enum,

	/// Surface pattern.
	pub Pattern: crate::Surface::Pattern::Enum,

	/// Surface kind.
	pub SurfaceKind: crate::Surface::Kind::Enum,

	/// Owning plane label.
	pub Owner: String,

	/// Reply policy label.
	pub ReplyPolicy: String,

	/// Effect policy label.
	pub EffectPolicy: String,

	/// Guard label.
	pub Guard: String,

	/// Session scope label.
	pub SessionScope: String,

	/// Direction label.
	pub Direction: String,

	/// Capability label.
	pub Capability: String,

	/// Build tier label.
	pub Tier: String,

	/// Provenance label.
	pub Provenance: String,

	/// Measurement family label.
	pub Measurement: String,

	/// Portable weight.
	pub Weight: u32,
}

/// Maps facts and closed families onto the universal primitive dimensions.
pub mod Map {
	/// Mapping of one fact row.
	pub fn Of(Fact: &super::ShapeFact) -> super::ShapeMapping {
		match Fact {
			super::ShapeFact::Surface(Row) => {
				super::ShapeMapping {
					NodeKind: crate::Notice::NodeKind::Enum::SurfaceBoundary,

					RelationKind: crate::Notice::RelationKind::Enum::Owns,

					Pattern: Row.Pattern,

					SurfaceKind: Row.Kind,

					Owner: Row.Owner.clone(),

					ReplyPolicy: Row.ReplyPolicy.clone(),

					EffectPolicy: Row.EffectPolicy.clone(),

					Guard: Row.Guard.clone(),

					SessionScope: Row.SessionScope.clone(),

					Direction: Row.Direction.clone(),

					Capability: Row.Capability.clone(),

					Tier: Row.Tier.clone(),

					Provenance: Row.Provenance.clone(),

					Measurement: Row.Family.clone(),

					Weight: Row.Weight,
				}
			},

			_ => {
				let Category = Fact.Category();

				let mut Out = For_Category(Category);

				Out.Provenance = Fact.Provenance();

				Out.Weight = Fact.Weight();

				match Fact {
					super::ShapeFact::Provider(Each) => {
						Out.Pattern = Each.Pattern
					},

					super::ShapeFact::Wire(Each) => Out.Pattern = Each.Pattern,

					_ => {},
				}

				Out
			},
		}
	}

	/// Default mapping of one closed shape category.
	pub fn For_Category(
		Category: super::ShapeCategory::Enum,
	) -> super::ShapeMapping {
		use crate::Surface::Pattern::Enum as Pattern;

		let NodeKind = Category.Node_Kind();

		let RelationKind = Category.Relation_Kind();

		let SurfaceKind = Category.Surface_Kind();

		let (Owner, ReplyPolicy, SessionScope, Direction, Tier) = match Category
		{
			super::ShapeCategory::Enum::Declaration => {
				("Maintain", "None", "Stateless", "Local", "All")
			},

			super::ShapeCategory::Enum::Protocol => {
				(
					"StockRenderer",
					"AwaitRenderer",
					"Session",
					"Bidirectional",
					"Stock",
				)
			},

			super::ShapeCategory::Enum::Command => {
				("StockRenderer", "Reply", "Window", "ClientToHost", "Stock")
			},

			super::ShapeCategory::Enum::ContextKey => {
				("StockRenderer", "None", "Window", "Local", "Stock")
			},

			super::ShapeCategory::Enum::Provider => {
				("Mountain", "NoReply", "Session", "ClientToHost", "Mountain")
			},

			super::ShapeCategory::Enum::Object => {
				("Mountain", "NoReply", "Session", "ClientToHost", "Mountain")
			},

			super::ShapeCategory::Enum::Contribution => {
				("StockRenderer", "Reply", "Window", "ClientToHost", "Stock")
			},

			super::ShapeCategory::Enum::Wire => {
				("Mountain", "Reply", "Session", "ClientToHost", "Mountain")
			},

			super::ShapeCategory::Enum::Event => {
				("StockRenderer", "NoReply", "Session", "HostToClient", "Stock")
			},

			super::ShapeCategory::Enum::State => {
				("Mountain", "Reply", "Window", "Bidirectional", "Mountain")
			},

			super::ShapeCategory::Enum::Effect => {
				("Mountain", "NoReply", "Session", "ClientToHost", "Mountain")
			},

			super::ShapeCategory::Enum::Handle => {
				("Mountain", "NoReply", "Session", "ClientToHost", "Mountain")
			},

			super::ShapeCategory::Enum::Derivation => {
				("Maintain", "None", "Stateless", "Local", "All")
			},

			super::ShapeCategory::Enum::BuildProfile => {
				("Maintain", "None", "Stateless", "Local", "All")
			},

			super::ShapeCategory::Enum::Version => {
				("Maintain", "None", "Stateless", "Local", "All")
			},

			super::ShapeCategory::Enum::SurfaceBoundary => {
				("StockRenderer", "None", "Session", "Local", "Stock")
			},
		};

		super::ShapeMapping {
			NodeKind,

			RelationKind,

			Pattern: Category.Pattern(),

			SurfaceKind,

			Owner: Owner.to_string(),

			ReplyPolicy: ReplyPolicy.to_string(),

			EffectPolicy: "None".to_string(),

			Guard: "OwnerGate".to_string(),

			SessionScope: SessionScope.to_string(),

			Direction: Direction.to_string(),

			Capability: "TierSurface".to_string(),

			Tier: Tier.to_string(),

			Provenance: String::new(),

			Measurement: Category.As_Str().to_string(),

			Weight: 1,
		}
	}

	/// Mapping of one normalized type kind (always a Type node contained by the
	/// shape catalog).
	pub fn For_Type_Kind(
		Kind: super::super::TypeKind::Enum,
	) -> super::ShapeMapping {
		let mut Out = For_Category(super::ShapeCategory::Enum::Declaration);

		Out.NodeKind = crate::Notice::NodeKind::Enum::Type;

		Out.RelationKind = crate::Notice::RelationKind::Enum::Contains;

		Out.Pattern = crate::Surface::Pattern::Enum::LocalOnly;

		Out.Capability = Kind.As_Str().to_string();

		Out.Measurement = String::from("TypeShape");

		Out
	}
}

/// One typed shape catalog.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShapeFactCatalog {
	/// Every shape fact.
	pub Facts: Vec<ShapeFact>,
}

impl ShapeFactCatalog {
	/// Empty catalog.
	pub fn New() -> Self { Self { Facts: Vec::new() } }

	/// Appends one fact.
	pub fn Push(&mut self, Fact: ShapeFact) { self.Facts.push(Fact); }

	/// Number of facts.
	pub fn Len(&self) -> usize { self.Facts.len() }

	/// Whether the catalog has no facts.
	pub fn Is_Empty(&self) -> bool { self.Facts.is_empty() }

	/// Every fact of one category.
	pub fn By_Category(
		&self,

		Category: ShapeCategory::Enum,
	) -> Vec<&ShapeFact> {
		self.Facts.iter().filter(|Each| Each.Category() == Category).collect()
	}

	/// Every mapping row for every fact.
	pub fn Mappings(&self) -> Vec<ShapeMapping> {
		self.Facts.iter().map(Map::Of).collect()
	}
}

/// Pure extraction constructors from typed upstream rows.
pub mod Extract {
	/// Builds one Declaration fact from a typed declaration row.
	pub fn Declaration(
		Name: &str,

		Kind: super::super::DeclarationKind::Enum,

		Text: &str,

		Source: &str,

		Provenance: &str,

		Weight: u32,
	) -> super::ShapeFact {
		let Type = super::super::Parse::Declaration(Name, Kind, Text);

		super::ShapeFact::Declaration(super::DeclarationFact {
			ID: format!("Declaration:{}", Name),
			Name: Name.to_string(),
			Kind,
			Type,
			Source: Source.to_string(),
			Provenance: Provenance.to_string(),
			Weight,
		})
	}

	/// Builds one Protocol shape fact from a shape name, channel and method
	/// signature rows.
	pub fn Protocol(
		Shape: &str,

		Channel: &str,

		Methods: Vec<(&str, &str, bool, bool)>,

		Source: &str,

		Provenance: &str,

		Weight: u32,
	) -> super::ShapeFact {
		let Rows: Vec<super::ProtocolMethodFact> = Methods
			.into_iter()
			.map(|(Method, Signature, Event, Register)| {
				super::ProtocolMethodFact {
					Shape: Shape.to_string(),
					Method: Method.to_string(),
					Type: super::super::Parse::Signature(Signature),
					Event,
					Register,
				}
			})
			.collect();

		super::ShapeFact::Protocol(super::ProtocolShapeFact {
			ID: format!("Protocol:{}", Shape),
			Shape: Shape.to_string(),
			Channel: Channel.to_string(),
			Methods: Rows,
			Source: Source.to_string(),
			Provenance: Provenance.to_string(),
			Weight,
		})
	}

	/// Builds one Command fact.
	pub fn Command(
		Command: &str,

		Source: &str,

		Provenance: &str,

		Weight: u32,
	) -> super::ShapeFact {
		super::ShapeFact::Command(super::CommandFact {
			ID: format!("Command:{}", Command),
			Command: Command.to_string(),
			Source: Source.to_string(),
			Provenance: Provenance.to_string(),
			Weight,
		})
	}

	/// Builds one ContextKey fact.
	pub fn Context_Key(
		Key: &str,

		Source: &str,

		Provenance: &str,

		Weight: u32,
	) -> super::ShapeFact {
		super::ShapeFact::ContextKey(super::ContextKeyFact {
			ID: format!("ContextKey:{}", Key),
			Key: Key.to_string(),
			Source: Source.to_string(),
			Provenance: Provenance.to_string(),
			Weight,
		})
	}

	/// Builds one Contribution fact.
	pub fn Contribution(
		Kind: &str,

		Name: &str,

		Source: &str,

		Provenance: &str,

		Weight: u32,
	) -> super::ShapeFact {
		super::ShapeFact::Contribution(super::ContributionFact {
			ID: format!("Contribution:{}:{}", Kind, Name),
			Contribution_Kind: Kind.to_string(),
			Name: Name.to_string(),
			Source: Source.to_string(),
			Provenance: Provenance.to_string(),
			Weight,
		})
	}

	/// Builds one BuildProfile shape fact.
	pub fn Build_Profile(
		Profile: &str,

		Tier: &str,

		Capability: &str,

		Source: &str,

		Provenance: &str,

		Weight: u32,
	) -> super::ShapeFact {
		super::ShapeFact::BuildProfile(super::BuildProfileShapeFact {
			ID: format!("BuildProfile:{}", Profile),
			Profile: Profile.to_string(),
			Tier: Tier.to_string(),
			Capability: Capability.to_string(),
			Source: Source.to_string(),
			Provenance: Provenance.to_string(),
			Weight,
		})
	}

	/// Builds one Version shape fact.
	pub fn Version(
		Version: &str,

		Digest: &str,

		Source: &str,

		Provenance: &str,

		Weight: u32,
	) -> super::ShapeFact {
		super::ShapeFact::Version(super::VersionShapeFact {
			ID: format!("Version:{}", Version),
			Version: Version.to_string(),
			Digest: Digest.to_string(),
			Source: Source.to_string(),
			Provenance: Provenance.to_string(),
			Weight,
		})
	}

	/// Builds a catalog from canonical SurfaceDescriptor rows; every row is
	/// carried unchanged as the typed Surface variant.
	pub fn Descriptor_Rows(
		Rows: &[crate::Surface::Descriptor::Struct],
	) -> super::ShapeFactCatalog {
		let mut Out = super::ShapeFactCatalog::New();

		for Row in Rows {
			Out.Push(super::ShapeFact::Surface(Row.clone()));
		}

		Out
	}
}

/// Typed difference between two shape catalogs (old/new versions).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShapeDiff {
	/// Identities present only in the newer catalog.
	pub Added: Vec<String>,

	/// Identities present only in the older catalog.
	pub Removed: Vec<String>,

	/// Identities present in both whose signature changed.
	pub Changed: Vec<String>,
}

impl ShapeDiff {
	/// Whether the two catalogs are identical.
	pub fn Is_Empty(&self) -> bool {
		self.Added.is_empty()
			&& self.Removed.is_empty()
			&& self.Changed.is_empty()
	}

	/// Total number of differences.
	pub fn Len(&self) -> usize {
		self.Added.len() + self.Removed.len() + self.Changed.len()
	}
}

/// Computes the typed difference between two shape catalogs.
pub fn Diff(Left: &ShapeFactCatalog, Right: &ShapeFactCatalog) -> ShapeDiff {
	let mut Out = ShapeDiff::default();

	for Fact in &Left.Facts {
		let ID = Fact.ID();

		match Right.Facts.iter().find(|Each| Each.ID() == ID) {
			None => {
				if !Out.Removed.contains(&ID) {
					Out.Removed.push(ID);
				}
			},

			Some(Other) => {
				if Fact.Signature() != Other.Signature()
					&& !Out.Changed.contains(&ID)
				{
					Out.Changed.push(ID);
				}
			},
		}
	}

	for Fact in &Right.Facts {
		let ID = Fact.ID();

		if !Left.Facts.iter().any(|Each| Each.ID() == ID)
			&& !Out.Added.contains(&ID)
		{
			Out.Added.push(ID);
		}
	}

	Out
}

/// One version compatibility overlay over two shape catalogs.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CompatibilityOverlay {
	/// Older upstream version.
	pub From_Version: String,

	/// Newer upstream version.
	pub To_Version: String,

	/// Added identities.
	pub Added: Vec<String>,

	/// Removed identities (incompatible when non-empty).
	pub Removed: Vec<String>,

	/// Changed identities.
	pub Changed: Vec<String>,

	/// Whether every older shape is preserved (no removals).
	pub Compatible: bool,
}

/// Builds the typed compatibility overlay between an older and a newer catalog.
pub fn Overlay(
	Left: &ShapeFactCatalog,

	Right: &ShapeFactCatalog,

	From_Version: &str,

	To_Version: &str,
) -> CompatibilityOverlay {
	let Diff = Diff(Left, Right);

	CompatibilityOverlay {
		From_Version: From_Version.to_string(),

		To_Version: To_Version.to_string(),

		Compatible: Diff.Removed.is_empty(),

		Added: Diff.Added,

		Removed: Diff.Removed,

		Changed: Diff.Changed,
	}
}
