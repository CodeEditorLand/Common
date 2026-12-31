//! # SurfaceTaxonomy::Mapping: closed owner/policy/scope families and the Surface specialization map
//!
//! ## Contract
//!
//! - Closed descriptor label families: Owner, ReplyPolicy, EffectPolicy, Guard,
//!   SessionScope, Direction and Tier each expose ALL, As_Str, From_Str and
//!   Is_Known; they reconcile the string labels in the core
//!   Common::Surface::Descriptor::Struct with the owning planes and policies.
//! - SurfaceRow is the per-pattern specialization of Surface<P> / Bridge<P>
//!   inside the universal graph: pattern, default surface kind, node kind,
//!   primary relation, transport/codec/reply/scope defaults, the associated type
//!   slots (Request, Response, Event, StreamItem, Handle, Key, Value, Arguments,
//!   Result) and the surface aliases (RpcSurface, EventSurface, ...).
//! - Surface::Rows() covers every Pattern::Enum exactly once and maps every
//!   Kind::Enum to at least one pattern, so the closed families are exhaustive.
//! - Validate_Descriptor_Labels checks every descriptor row's direction, session
//!   scope, reply policy, effect policy, guard, owner and tier label against the
//!   closed families.
//!
//! ## Limits
//!
//! - Label normalization only; runtime policy enforcement stays with the owning
//!   Elements and the core Surface::Runtime gate.

/// Closed owning-plane family (Descriptor::Owner).
pub mod Owner {
	/// One owning plane.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		StockRenderer,
		Mountain,
		Node,
		Sky,
		Wind,
		Cocoon,
		External,
		Maintain,
		Rest,
		Hosted,
		None,
	}

	impl Enum {
		/// Every canonical owner plane.
		pub const ALL:&[Enum] = &[
			Enum::StockRenderer,
			Enum::Mountain,
			Enum::Node,
			Enum::Sky,
			Enum::Wind,
			Enum::Cocoon,
			Enum::External,
			Enum::Maintain,
			Enum::Rest,
			Enum::Hosted,
			Enum::None,
		];

		/// Canonical owner label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::StockRenderer => "StockRenderer",
				Enum::Mountain => "Mountain",
				Enum::Node => "Node",
				Enum::Sky => "Sky",
				Enum::Wind => "Wind",
				Enum::Cocoon => "Cocoon",
				Enum::External => "External",
				Enum::Maintain => "Maintain",
				Enum::Rest => "Rest",
				Enum::Hosted => "Hosted",
				Enum::None => "None",
			}
		}

		/// Parses a canonical owner label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}

		/// Whether a descriptor owner label names this closed family or a shared
		/// owner identity (for example Hosted::Registration::Broker).
		pub fn Is_Known(Text:&str) -> bool {
			let Trimmed = Text.trim();

			if Trimmed.is_empty() {
				return false;
			}

			if Self::From_Str(Trimmed).is_some() {
				return true;
			}

			["Hosted::", "Store::", "Common::", "Maintain.", "Rest.", "Derived."]
				.iter()
				.any(|Prefix| Trimmed.starts_with(Prefix))
		}
	}
}

/// Closed reply-policy family (Descriptor::ReplyPolicy).
pub mod ReplyPolicy {
	/// One reply policy.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		AwaitRenderer,
		Reply,
		NoReply,
		RefuseNoRenderer,
		None,
	}

	impl Enum {
		/// Every reply policy.
		pub const ALL:&[Enum] = &[
			Enum::AwaitRenderer,
			Enum::Reply,
			Enum::NoReply,
			Enum::RefuseNoRenderer,
			Enum::None,
		];

		/// Canonical reply-policy label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::AwaitRenderer => "AwaitRenderer",
				Enum::Reply => "Reply",
				Enum::NoReply => "NoReply",
				Enum::RefuseNoRenderer => "RefuseNoRenderer",
				Enum::None => "None",
			}
		}

		/// Parses a canonical reply-policy label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}
	}
}

/// Closed effect-policy family (Descriptor::EffectPolicy).
pub mod EffectPolicy {
	/// One effect policy.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		None,
		EffectClaims,
		EffectLedger,
	}

	impl Enum {
		/// Every effect policy.
		pub const ALL:&[Enum] = &[Enum::None, Enum::EffectClaims, Enum::EffectLedger];

		/// Canonical effect-policy label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::None => "None",
				Enum::EffectClaims => "EffectClaims",
				Enum::EffectLedger => "EffectLedger",
			}
		}

		/// Parses a canonical effect-policy label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}

		/// Whether a descriptor effect-policy label names this family or an
		/// upstream side-effect label from Store::Derived::MainThreadProtocol.
		pub fn Is_Known(Text:&str) -> bool {
			let Trimmed = Text.trim();

			Trimmed.is_empty()
				|| Self::From_Str(Trimmed).is_some()
				|| matches!(Trimmed, "StockOnly" | "MountainOnly" | "NonOverlapping")
		}
	}
}

/// Closed guard family (Descriptor::Guard).
pub mod Guard {
	/// One guard.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		OwnerGate,
		RendererCanReply,
		Tier,
		SwallowPolicy,
		RegistrationBroker,
		ObjectRegistry,
		None,
	}

	impl Enum {
		/// Every guard family.
		pub const ALL:&[Enum] = &[
			Enum::OwnerGate,
			Enum::RendererCanReply,
			Enum::Tier,
			Enum::SwallowPolicy,
			Enum::RegistrationBroker,
			Enum::ObjectRegistry,
			Enum::None,
		];

		/// Canonical guard label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::OwnerGate => "OwnerGate",
				Enum::RendererCanReply => "RendererCanReply",
				Enum::Tier => "Tier",
				Enum::SwallowPolicy => "SwallowPolicy",
				Enum::RegistrationBroker => "Hosted::Registration::Broker",
				Enum::ObjectRegistry => "Hosted::Object::Registry",
				Enum::None => "None",
			}
		}

		/// Parses a canonical guard label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}

		/// Whether a descriptor guard label names this family (including
		/// OwnerGate:<Host> parameterized owner gates).
		pub fn Is_Known(Text:&str) -> bool {
			let Trimmed = Text.trim();

			Trimmed.is_empty()
				|| Self::From_Str(Trimmed).is_some()
				|| Trimmed.starts_with("OwnerGate:")
		}
	}
}

/// Closed session-scope family (Descriptor::SessionScope).
pub mod SessionScope {
	/// One session scope.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		Session,
		Window,
		Global,
		Stateless,
	}

	impl Enum {
		/// Every session scope.
		pub const ALL:&[Enum] = &[
			Enum::Session,
			Enum::Window,
			Enum::Global,
			Enum::Stateless,
		];

		/// Canonical scope label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Session => "Session",
				Enum::Window => "Window",
				Enum::Global => "Global",
				Enum::Stateless => "Stateless",
			}
		}

		/// Parses a canonical scope label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}
	}
}

/// Closed direction family (Descriptor::Direction).
pub mod Direction {
	/// One direction.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		ClientToHost,
		HostToClient,
		Bidirectional,
		Local,
	}

	impl Enum {
		/// Every direction.
		pub const ALL:&[Enum] = &[
			Enum::ClientToHost,
			Enum::HostToClient,
			Enum::Bidirectional,
			Enum::Local,
		];

		/// Canonical direction label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::ClientToHost => "ClientToHost",
				Enum::HostToClient => "HostToClient",
				Enum::Bidirectional => "Bidirectional",
				Enum::Local => "Local",
			}
		}

		/// Parses a canonical direction label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}
	}
}

/// Closed build-tier family (Descriptor::Tier).
pub mod Tier {
	/// One build tier.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		Mountain,
		Node,
		Stock,
		All,
	}

	impl Enum {
		/// Every build tier.
		pub const ALL:&[Enum] = &[Enum::Mountain, Enum::Node, Enum::Stock, Enum::All];

		/// Canonical tier label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Mountain => "Mountain",
				Enum::Node => "Node",
				Enum::Stock => "Stock",
				Enum::All => "All",
			}
		}

		/// Parses a canonical tier label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}

		/// Whether a descriptor tier label names this family (including a
		/// resolved default tier label).
		pub fn Is_Known(Text:&str) -> bool {
			let Trimmed = Text.trim();

			Trimmed.is_empty()
				|| Self::From_Str(Trimmed).is_some()
				|| Trimmed.starts_with("Tier")
		}
	}
}

/// One pattern specialization row of Surface<P> / Bridge<P>.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceRow {
	/// Pattern this row specializes.
	pub Pattern:super::super::Surface::Pattern::Enum,

	/// Surface kind the pattern usually belongs to.
	pub SurfaceKind:super::super::Surface::Kind::Enum,

	/// Universal graph node kind of the row.
	pub NodeKind:super::super::Surface::Graph::NodeKind::Enum,

	/// Primary universal graph relation of the row.
	pub RelationKind:super::super::Surface::Graph::RelationKind::Enum,

	/// Whether the pattern carries a transport.
	pub Has_Transport:bool,

	/// Default codec for the pattern.
	pub Codec:&'static str,

	/// Default reply policy for the pattern.
	pub ReplyPolicy:&'static str,

	/// Default session scope for the pattern.
	pub SessionScope:&'static str,

	/// Default direction for the pattern.
	pub Direction:&'static str,

	/// Default guard for the pattern.
	pub Guard:&'static str,

	/// Surface alias name (RpcSurface, EventSurface, ...).
	pub Alias:&'static str,

	/// Associated type slots of the pattern (Request, Response, ...).
	pub Associated:&'static [&'static str],
}

/// The surface specialization map: one row per closed pattern.
pub mod Surface {
	/// Every pattern specialization row in stable pattern order.
	pub fn Rows() -> Vec<super::SurfaceRow> {
		use super::super::super::Surface::Graph::NodeKind::Enum as Node;
		use super::super::super::Surface::Graph::RelationKind::Enum as Relation;
		use super::super::super::Surface::Kind::Enum as Kind;
		use super::super::super::Surface::Pattern::Enum as Pattern;

		vec![
			super::SurfaceRow {
				Pattern:Pattern::RequestResponse,
				SurfaceKind:Kind::MainThreadProtocol,
				NodeKind:Node::Operation,
				RelationKind:Relation::Routes,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"AwaitRenderer",
				SessionScope:"Session",
				Direction:"ClientToHost",
				Guard:"OwnerGate",
				Alias:"RpcSurface",
				Associated:&["Request", "Response", "Arguments", "Result"],
			},
			super::SurfaceRow {
				Pattern:Pattern::Notification,
				SurfaceKind:Kind::MainThreadProtocol,
				NodeKind:Node::Operation,
				RelationKind:Relation::Routes,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"NoReply",
				SessionScope:"Session",
				Direction:"ClientToHost",
				Guard:"OwnerGate",
				Alias:"NotificationSurface",
				Associated:&["Request", "Arguments"],
			},
			super::SurfaceRow {
				Pattern:Pattern::Event,
				SurfaceKind:Kind::MainThreadProtocol,
				NodeKind:Node::Operation,
				RelationKind:Relation::Routes,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"NoReply",
				SessionScope:"Session",
				Direction:"HostToClient",
				Guard:"OwnerGate",
				Alias:"EventSurface",
				Associated:&["Event"],
			},
			super::SurfaceRow {
				Pattern:Pattern::Stream,
				SurfaceKind:Kind::HostBoundaryIPC,
				NodeKind:Node::Operation,
				RelationKind:Relation::Encodes,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"Reply",
				SessionScope:"Session",
				Direction:"Bidirectional",
				Guard:"OwnerGate",
				Alias:"StreamSurface",
				Associated:&["StreamItem", "Handle"],
			},
			super::SurfaceRow {
				Pattern:Pattern::ProviderRegistration,
				SurfaceKind:Kind::Provider,
				NodeKind:Node::Operation,
				RelationKind:Relation::Implements,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"NoReply",
				SessionScope:"Session",
				Direction:"ClientToHost",
				Guard:"Hosted::Registration::Broker",
				Alias:"ProviderSurface",
				Associated:&["Request", "Response", "Handle"],
			},
			super::SurfaceRow {
				Pattern:Pattern::ObjectHandle,
				SurfaceKind:Kind::ObjectHandle,
				NodeKind:Node::State,
				RelationKind:Relation::Owns,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"NoReply",
				SessionScope:"Session",
				Direction:"ClientToHost",
				Guard:"Hosted::Object::Registry",
				Alias:"HandleSurface",
				Associated:&["Handle", "Key"],
			},
			super::SurfaceRow {
				Pattern:Pattern::StateSnapshot,
				SurfaceKind:Kind::State,
				NodeKind:Node::State,
				RelationKind:Relation::Profiles,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"Reply",
				SessionScope:"Window",
				Direction:"Bidirectional",
				Guard:"OwnerGate",
				Alias:"StateSurface",
				Associated:&["Key", "Value"],
			},
			super::SurfaceRow {
				Pattern:Pattern::Effect,
				SurfaceKind:Kind::Effect,
				NodeKind:Node::Effect,
				RelationKind:Relation::Measures,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"NoReply",
				SessionScope:"Session",
				Direction:"ClientToHost",
				Guard:"OwnerGate",
				Alias:"EffectSurface",
				Associated:&["Request", "Result"],
			},
			super::SurfaceRow {
				Pattern:Pattern::Callback,
				SurfaceKind:Kind::Provider,
				NodeKind:Node::Operation,
				RelationKind:Relation::Implements,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"NoReply",
				SessionScope:"Session",
				Direction:"Bidirectional",
				Guard:"OwnerGate",
				Alias:"CallbackSurface",
				Associated:&["Event", "Handle"],
			},
			super::SurfaceRow {
				Pattern:Pattern::Command,
				SurfaceKind:Kind::Contribution,
				NodeKind:Node::Operation,
				RelationKind:Relation::Routes,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"Reply",
				SessionScope:"Window",
				Direction:"ClientToHost",
				Guard:"OwnerGate",
				Alias:"CommandSurface",
				Associated:&["Request", "Response", "Arguments"],
			},
			super::SurfaceRow {
				Pattern:Pattern::WebviewMessage,
				SurfaceKind:Kind::WorkbenchService,
				NodeKind:Node::Operation,
				RelationKind:Relation::Encodes,
				Has_Transport:true,
				Codec:"Hosted::Boundary",
				ReplyPolicy:"NoReply",
				SessionScope:"Window",
				Direction:"Bidirectional",
				Guard:"OwnerGate",
				Alias:"WebviewSurface",
				Associated:&["Request", "Event", "Handle"],
			},
			super::SurfaceRow {
				Pattern:Pattern::ExternalProtocol,
				SurfaceKind:Kind::ExternalProtocol,
				NodeKind:Node::Operation,
				RelationKind:Relation::Encodes,
				Has_Transport:true,
				Codec:"Contract::CrossLanguage",
				ReplyPolicy:"Reply",
				SessionScope:"Session",
				Direction:"Bidirectional",
				Guard:"OwnerGate",
				Alias:"ExternalProtocolSurface",
				Associated:&["Request", "Response", "Event", "StreamItem"],
			},
			super::SurfaceRow {
				Pattern:Pattern::Derivation,
				SurfaceKind:Kind::BuildDerivation,
				NodeKind:Node::Derivation,
				RelationKind:Relation::Derives,
				Has_Transport:false,
				Codec:"None",
				ReplyPolicy:"None",
				SessionScope:"Stateless",
				Direction:"Local",
				Guard:"OwnerGate",
				Alias:"DerivationSurface",
				Associated:&["Key", "Value"],
			},
			super::SurfaceRow {
				Pattern:Pattern::LocalOnly,
				SurfaceKind:Kind::UserInterfaceLocalOnly,
				NodeKind:Node::Operation,
				RelationKind:Relation::Contains,
				Has_Transport:false,
				Codec:"None",
				ReplyPolicy:"None",
				SessionScope:"Stateless",
				Direction:"Local",
				Guard:"None",
				Alias:"LocalSurface",
				Associated:&["Request", "Response", "Event"],
			},
		]
	}

	/// The specialization row of one pattern, or None.
	pub fn Of(Pattern:super::super::super::Surface::Pattern::Enum) -> Option<super::SurfaceRow> {
		Rows().into_iter().find(|Each| Each.Pattern == Pattern)
	}

	/// Every surface kind mapped by the specialization rows.
	pub fn Surface_Kinds() -> Vec<super::super::super::Surface::Kind::Enum> {
		let mut Out:Vec<super::super::super::Surface::Kind::Enum> = Vec::new();

		for Row in Rows() {
			if !Out.contains(&Row.SurfaceKind) {
				Out.push(Row.SurfaceKind);
			}
		}

		Out
	}

	/// Every associated type slot named by the specialization rows.
	pub fn Associated_Type_Names() -> Vec<&'static str> {
		let mut Out:Vec<&'static str> = Vec::new();

		for Row in Rows() {
			for Name in Row.Associated {
				if !Out.contains(Name) {
					Out.push(*Name);
				}
			}
		}

		Out
	}
}

/// Validates the closed descriptor labels of one row.
pub fn Validate_Descriptor_Labels(Row:&super::super::Surface::Descriptor::Struct) -> Result<(), String> {
	if super::super::Surface::Pattern::Enum::From_Str(Row.Pattern.As_Str()) != Some(Row.Pattern) {
		return Err(format!("surface-taxonomy {}: pattern label is not closed", Row.ID));
	}

	if Direction::Enum::From_Str(&Row.Direction).is_none() {
		return Err(format!(
			"surface-taxonomy {}: direction {} is not in the closed Direction family",
			Row.ID, Row.Direction
		));
	}

	if SessionScope::Enum::From_Str(&Row.SessionScope).is_none() {
		return Err(format!(
			"surface-taxonomy {}: session scope {} is not in the closed SessionScope family",
			Row.ID, Row.SessionScope
		));
	}

	if ReplyPolicy::Enum::From_Str(&Row.ReplyPolicy).is_none() {
		return Err(format!(
			"surface-taxonomy {}: reply policy {} is not in the closed ReplyPolicy family",
			Row.ID, Row.ReplyPolicy
		));
	}

	if !EffectPolicy::Enum::Is_Known(&Row.EffectPolicy) {
		return Err(format!(
			"surface-taxonomy {}: effect policy {} is not in the closed EffectPolicy family",
			Row.ID, Row.EffectPolicy
		));
	}

	if !Guard::Enum::Is_Known(&Row.Guard) {
		return Err(format!(
			"surface-taxonomy {}: guard {} is not in the closed Guard family",
			Row.ID, Row.Guard
		));
	}

	if !Owner::Enum::Is_Known(&Row.Owner) {
		return Err(format!(
			"surface-taxonomy {}: owner {} is not a known owning plane",
			Row.ID, Row.Owner
		));
	}

	if !Tier::Enum::Is_Known(&Row.Tier) {
		return Err(format!(
			"surface-taxonomy {}: tier {} is not in the closed Tier family",
			Row.ID, Row.Tier
		));
	}

	Ok(())
}
