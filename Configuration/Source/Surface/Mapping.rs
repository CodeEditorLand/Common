//! # Surface::Mapping: closed owner/policy/scope families and the Surface specialization map
//!
//! ## Contract
//!
//! - Closed descriptor label families: Owner, ReplyPolicy, EffectPolicy, Guard,
//!   SessionScope, Direction and Tier each expose ALL, As_Str, From_Str and
//!   Is_Known; they reconcile the string labels in the core
//!   Common::Surface::Descriptor::Struct with the owning planes and policies.
//! - SurfaceRow is the per-pattern specialization of Surface<P> / Bridge<P>
//!   inside the universal graph: pattern, default surface kind, node kind,
//!   primary relation, transport/codec/reply/scope defaults, the associated
//!   type slots (Request, Response, Event, StreamItem, Handle, Key, Value,
//!   Arguments, Result) and the surface aliases (RpcSurface, EventSurface,
//!   ...).
//! - Surface::Rows() covers every Pattern::Enum exactly once and maps every
//!   Kind::Enum to at least one pattern, so the closed families are exhaustive.
//! - Validate_Descriptor_Labels checks every descriptor row's direction,
//!   session scope, reply policy, effect policy, guard, owner and tier label
//!   against the closed families.
//!
//! ## Limits
//!
//! - Label normalization only; runtime policy enforcement stays with the owning
//!   Elements and the core Surface::Runtime gate.

// Closed owning-plane family (Descriptor::Owner).
Carrier::Define_Closed_Module!(
	Owner,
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
	None
);

impl Owner::Enum {
	/// Whether a descriptor owner label names this closed family or a shared
	/// owner identity (for example Hosted::Registration::Broker).
	pub fn Is_Known(Text: &str) -> bool {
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

// Closed reply-policy family (Descriptor::ReplyPolicy).
Carrier::Define_Closed_Module!(
	ReplyPolicy,
	AwaitRenderer,
	Reply,
	NoReply,
	RefuseNoRenderer,
	None
);

// Closed effect-policy family (Descriptor::EffectPolicy).
Carrier::Define_Closed_Module!(
	EffectPolicy,
	None,
	EffectClaims,
	EffectLedger,
	Disabled
);

impl EffectPolicy::Enum {
	/// Whether a descriptor effect-policy label names this family or an
	/// upstream side-effect label from Store::Derived::MainThreadProtocol.
	pub fn Is_Known(Text: &str) -> bool {
		let Trimmed = Text.trim();

		Trimmed.is_empty()
			|| Self::From_Str(Trimmed).is_some()
			|| matches!(
				Trimmed,
				"StockOnly" | "MountainOnly" | "NonOverlapping"
			)
	}
}

// Closed guard family (Descriptor::Guard).
Carrier::Define_Closed_Module!(
	Guard,
	Labels = [
		"OwnerGate",
		"RendererCanReply",
		"Tier",
		"SwallowPolicy",
		"Hosted::Registration::Broker",
		"Hosted::Object::Registry",
		"None"
	],
	OwnerGate,
	RendererCanReply,
	Tier,
	SwallowPolicy,
	RegistrationBroker,
	ObjectRegistry,
	None
);

impl Guard::Enum {
	/// Whether a descriptor guard label names this family (including
	/// OwnerGate:<Host> parameterized owner gates).
	pub fn Is_Known(Text: &str) -> bool {
		let Trimmed = Text.trim();

		Trimmed.is_empty()
			|| Self::From_Str(Trimmed).is_some()
			|| Trimmed.starts_with("OwnerGate:")
	}
}

// Closed session-scope family (Descriptor::SessionScope).
Carrier::Define_Closed_Module!(
	SessionScope,
	Session,
	Window,
	Global,
	Stateless
);

// Closed direction family (Descriptor::Direction).
Carrier::Define_Closed_Module!(
	Direction,
	ClientToHost,
	HostToClient,
	Bidirectional,
	Local
);

// Closed build-tier family (Descriptor::Tier).
Carrier::Define_Closed_Module!(Tier, Mountain, Node, Stock, All);

impl Tier::Enum {
	/// Whether a descriptor tier label names this family (including a
	/// resolved default tier label).
	pub fn Is_Known(Text: &str) -> bool {
		let Trimmed = Text.trim();

		Trimmed.is_empty()
			|| Self::From_Str(Trimmed).is_some()
			|| Trimmed.starts_with("Tier")
	}
}

/// One pattern specialization row of Surface<P> / Bridge<P>.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceRow {
	/// Pattern this row specializes.
	pub Pattern: crate::Surface::Pattern::Enum,

	/// Surface kind the pattern usually belongs to.
	pub SurfaceKind: crate::Surface::Kind::Enum,

	/// Universal graph node kind of the row.
	pub NodeKind: crate::Notice::NodeKind::Enum,

	/// Primary universal graph relation of the row.
	pub RelationKind: crate::Notice::RelationKind::Enum,

	/// Whether the pattern carries a transport.
	pub Has_Transport: bool,

	/// Default codec for the pattern.
	pub Codec: &'static str,

	/// Default reply policy for the pattern.
	pub ReplyPolicy: &'static str,

	/// Default session scope for the pattern.
	pub SessionScope: &'static str,

	/// Default direction for the pattern.
	pub Direction: &'static str,

	/// Default guard for the pattern.
	pub Guard: &'static str,

	/// Surface alias name (RpcSurface, EventSurface, ...).
	pub Alias: &'static str,

	/// Associated type slots of the pattern (Request, Response, ...).
	pub Associated: &'static [&'static str],
}

/// The surface specialization map: one row per closed pattern.
pub mod Surface {
	/// Every pattern specialization row in stable pattern order.
	pub fn Rows() -> Vec<super::SurfaceRow> {
		use crate::{
			Notice::{NodeKind::Enum as Node, RelationKind::Enum as Relation},
			Surface::{Kind::Enum as Kind, Pattern::Enum as Pattern},
		};

		vec![
			super::SurfaceRow {
				Pattern: Pattern::RequestResponse,

				SurfaceKind: Kind::MainThreadProtocol,

				NodeKind: Node::Operation,

				RelationKind: Relation::Routes,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "AwaitRenderer",

				SessionScope: "Session",

				Direction: "ClientToHost",

				Guard: "OwnerGate",

				Alias: "RpcSurface",

				Associated: &["Request", "Response", "Arguments", "Result"],
			},
			super::SurfaceRow {
				Pattern: Pattern::Notification,

				SurfaceKind: Kind::MainThreadProtocol,

				NodeKind: Node::Operation,

				RelationKind: Relation::Routes,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "NoReply",

				SessionScope: "Session",

				Direction: "ClientToHost",

				Guard: "OwnerGate",

				Alias: "NotificationSurface",

				Associated: &["Request", "Arguments"],
			},
			super::SurfaceRow {
				Pattern: Pattern::Event,

				SurfaceKind: Kind::MainThreadProtocol,

				NodeKind: Node::Operation,

				RelationKind: Relation::Routes,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "NoReply",

				SessionScope: "Session",

				Direction: "HostToClient",

				Guard: "OwnerGate",

				Alias: "EventSurface",

				Associated: &["Event"],
			},
			super::SurfaceRow {
				Pattern: Pattern::Stream,

				SurfaceKind: Kind::HostBoundaryIPC,

				NodeKind: Node::Operation,

				RelationKind: Relation::Encodes,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "Reply",

				SessionScope: "Session",

				Direction: "Bidirectional",

				Guard: "OwnerGate",

				Alias: "StreamSurface",

				Associated: &["StreamItem", "Handle"],
			},
			super::SurfaceRow {
				Pattern: Pattern::ProviderRegistration,

				SurfaceKind: Kind::Provider,

				NodeKind: Node::Operation,

				RelationKind: Relation::Implements,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "NoReply",

				SessionScope: "Session",

				Direction: "ClientToHost",

				Guard: "Hosted::Registration::Broker",

				Alias: "ProviderSurface",

				Associated: &["Request", "Response", "Handle"],
			},
			super::SurfaceRow {
				Pattern: Pattern::ObjectHandle,

				SurfaceKind: Kind::ObjectHandle,

				NodeKind: Node::State,

				RelationKind: Relation::Owns,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "NoReply",

				SessionScope: "Session",

				Direction: "ClientToHost",

				Guard: "Hosted::Object::Registry",

				Alias: "HandleSurface",

				Associated: &["Handle", "Key"],
			},
			super::SurfaceRow {
				Pattern: Pattern::StateSnapshot,

				SurfaceKind: Kind::State,

				NodeKind: Node::State,

				RelationKind: Relation::Profiles,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "Reply",

				SessionScope: "Window",

				Direction: "Bidirectional",

				Guard: "OwnerGate",

				Alias: "StateSurface",

				Associated: &["Key", "Value"],
			},
			super::SurfaceRow {
				Pattern: Pattern::Effect,

				SurfaceKind: Kind::Effect,

				NodeKind: Node::Effect,

				RelationKind: Relation::Measures,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "NoReply",

				SessionScope: "Session",

				Direction: "ClientToHost",

				Guard: "OwnerGate",

				Alias: "EffectSurface",

				Associated: &["Request", "Result"],
			},
			super::SurfaceRow {
				Pattern: Pattern::Callback,

				SurfaceKind: Kind::Provider,

				NodeKind: Node::Operation,

				RelationKind: Relation::Implements,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "NoReply",

				SessionScope: "Session",

				Direction: "Bidirectional",

				Guard: "OwnerGate",

				Alias: "CallbackSurface",

				Associated: &["Event", "Handle"],
			},
			super::SurfaceRow {
				Pattern: Pattern::Command,

				SurfaceKind: Kind::Contribution,

				NodeKind: Node::Operation,

				RelationKind: Relation::Routes,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "Reply",

				SessionScope: "Window",

				Direction: "ClientToHost",

				Guard: "OwnerGate",

				Alias: "CommandSurface",

				Associated: &["Request", "Response", "Arguments"],
			},
			super::SurfaceRow {
				Pattern: Pattern::WebviewMessage,

				SurfaceKind: Kind::WorkbenchService,

				NodeKind: Node::Operation,

				RelationKind: Relation::Encodes,

				Has_Transport: true,

				Codec: "Hosted::Boundary",

				ReplyPolicy: "NoReply",

				SessionScope: "Window",

				Direction: "Bidirectional",

				Guard: "OwnerGate",

				Alias: "WebviewSurface",

				Associated: &["Request", "Event", "Handle"],
			},
			super::SurfaceRow {
				Pattern: Pattern::ExternalProtocol,

				SurfaceKind: Kind::ExternalProtocol,

				NodeKind: Node::Operation,

				RelationKind: Relation::Encodes,

				Has_Transport: true,

				Codec: "Contract::CrossLanguage",

				ReplyPolicy: "Reply",

				SessionScope: "Session",

				Direction: "Bidirectional",

				Guard: "OwnerGate",

				Alias: "ExternalProtocolSurface",

				Associated: &["Request", "Response", "Event", "StreamItem"],
			},
			super::SurfaceRow {
				Pattern: Pattern::Derivation,

				SurfaceKind: Kind::BuildDerivation,

				NodeKind: Node::Derivation,

				RelationKind: Relation::Derives,

				Has_Transport: false,

				Codec: "None",

				ReplyPolicy: "None",

				SessionScope: "Stateless",

				Direction: "Local",

				Guard: "OwnerGate",

				Alias: "DerivationSurface",

				Associated: &["Key", "Value"],
			},
			super::SurfaceRow {
				Pattern: Pattern::LocalOnly,

				SurfaceKind: Kind::UserInterfaceLocalOnly,

				NodeKind: Node::Operation,

				RelationKind: Relation::Contains,

				Has_Transport: false,

				Codec: "None",

				ReplyPolicy: "None",

				SessionScope: "Stateless",

				Direction: "Local",

				Guard: "None",

				Alias: "LocalSurface",

				Associated: &["Request", "Response", "Event"],
			},
		]
	}

	/// The specialization row of one pattern, or None.
	pub fn Of(
		Pattern: crate::Surface::Pattern::Enum,
	) -> Option<super::SurfaceRow> {
		Rows().into_iter().find(|Each| Each.Pattern == Pattern)
	}

	/// Every surface kind mapped by the specialization rows.
	pub fn Surface_Kinds() -> Vec<crate::Surface::Kind::Enum> {
		let mut Out: Vec<crate::Surface::Kind::Enum> = Vec::new();

		for Row in Rows() {
			if !Out.contains(&Row.SurfaceKind) {
				Out.push(Row.SurfaceKind);
			}
		}

		Out
	}

	/// Every associated type slot named by the specialization rows.
	pub fn Associated_Type_Names() -> Vec<&'static str> {
		let mut Out: Vec<&'static str> = Vec::new();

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
pub fn Validate_Descriptor_Labels(
	Row: &crate::Surface::Descriptor::Struct,
) -> Result<(), String> {
	if crate::Surface::Pattern::Enum::From_Str(Row.Pattern.As_Str())
		!= Some(Row.Pattern)
	{
		return Err(format!(
			"surface-descriptor {}: pattern label is not closed",
			Row.ID
		));
	}

	if Direction::Enum::From_Str(&Row.Direction).is_none() {
		return Err(format!(
			"surface-descriptor {}: direction {} is not in the closed Direction family",
			Row.ID, Row.Direction
		));
	}

	if SessionScope::Enum::From_Str(&Row.SessionScope).is_none() {
		return Err(format!(
			"surface-descriptor {}: session scope {} is not in the closed SessionScope family",
			Row.ID, Row.SessionScope
		));
	}

	if ReplyPolicy::Enum::From_Str(&Row.ReplyPolicy).is_none() {
		return Err(format!(
			"surface-descriptor {}: reply policy {} is not in the closed ReplyPolicy family",
			Row.ID, Row.ReplyPolicy
		));
	}

	if !EffectPolicy::Enum::Is_Known(&Row.EffectPolicy) {
		return Err(format!(
			"surface-descriptor {}: effect policy {} is not in the closed EffectPolicy family",
			Row.ID, Row.EffectPolicy
		));
	}

	if !Guard::Enum::Is_Known(&Row.Guard) {
		return Err(format!(
			"surface-descriptor {}: guard {} is not in the closed Guard family",
			Row.ID, Row.Guard
		));
	}

	if !Owner::Enum::Is_Known(&Row.Owner) {
		return Err(format!(
			"surface-descriptor {}: owner {} is not a known owning plane",
			Row.ID, Row.Owner
		));
	}

	if !Tier::Enum::Is_Known(&Row.Tier) {
		return Err(format!(
			"surface-descriptor {}: tier {} is not in the closed Tier family",
			Row.ID, Row.Tier
		));
	}

	Ok(())
}
