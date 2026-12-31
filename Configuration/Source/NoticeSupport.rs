//! # Common::NoticeSupport: supporting types, channel model, views and aliases over the one `Notice<K: Kind>` struct
//!
//! ## Contract
//!
//! - One struct only: every collection/view/alias below reuses `crate::Notice::Notice<K>`
//!   or its row aliases; no parallel primitive/store/registry exists.
//! - Supporting enums are closed typed families (Authority, Ability, View, Store, Layout,
//!   Wire, Shape/Pattern, ChannelKind) with `ALL`/`As_Str`/`From_Str`; they carry no
//!   VS Code fact table (rows are derived from upstream facts through Rest -> Store -> Maintain).
//! - `ChannelSubject`/`Channel`/`ChannelRow` add the channel model carried by Notice
//!   (ChannelId/Key/Kind/Route/Table/Dispatch/Policy/Filter/Subscriber/Direction/Scope/
//!   Correlation/Sequence/Retention/Backpressure/Ack/Reply/Wire/Codec/Event/Message).
//! - Views (`NoticeSet`, `NoticeList`, `NoticePipeline`, `NoticeCompositionView`, `NoticeGate`,
//!   `NoticeValidator`, `NoticeProjection`, `NoticeVisitor`) are typed views over `NoticeRow`
//!   or `Notice<...>` instances.
//! - Compatibility aliases: `NoticeCatalog/Buffer/Knowledge/Graph/Composition/Process` are
//!   `crate::Notice::{Catalog,Buffer,Knowledge,Graph,Composition,Process}`; old
//!   Schema/Instance/Node/Edge/Graph/Role/Specialization names remain aliases in
//!   `Common::Surface` until task-182/190 finish migrating consumers.
//!
//! ## Limits
//!
//! - Type declarations and aliases only; generation stays with Maintain Derive/Codegen.

/// Closed authority family for Notice rows.
pub mod NoticeAuthorityKind {
	/// Owning plane of one Notice row.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		StockRenderer,
		Mountain,
		Node,
		External,
		Maintain,
		Rest,
	}

	impl Enum {
		/// Every authority in stable order.
		pub const ALL: &[Enum] = &[
			Enum::StockRenderer,
			Enum::Mountain,
			Enum::Node,
			Enum::External,
			Enum::Maintain,
			Enum::Rest,
		];

		/// Canonical authority label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::StockRenderer => "StockRenderer",
				Enum::Mountain => "Mountain",
				Enum::Node => "Node",
				Enum::External => "External",
				Enum::Maintain => "Maintain",
				Enum::Rest => "Rest",
			}
		}

		/// Parse a canonical authority label.
		pub fn From_Str(Text: &str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}
	}
}

/// Closed ability family.
pub mod NoticeAbilityKind {
	/// Operation ability of one Notice view.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Read, Write, Seek, Stream, Fold, Index, Validate, Project }

	impl Enum {
		/// Every ability in stable order.
		pub const ALL: &[Enum] = &[Enum::Read, Enum::Write, Enum::Seek, Enum::Stream, Enum::Fold, Enum::Index, Enum::Validate, Enum::Project];

		/// Canonical ability label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Read => "Read",
				Enum::Write => "Write",
				Enum::Seek => "Seek",
				Enum::Stream => "Stream",
				Enum::Fold => "Fold",
				Enum::Index => "Index",
				Enum::Validate => "Validate",
				Enum::Project => "Project",
			}
		}
	}
}

/// Closed view family.
pub mod NoticeViewKind {
	/// Read view over a Notice buffer/catalog.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Read, Seek, Stream, Window, Ring, Slice }

	impl Enum {
		/// Every view in stable order.
		pub const ALL: &[Enum] = &[Enum::Read, Enum::Seek, Enum::Stream, Enum::Window, Enum::Ring, Enum::Slice];

		/// Canonical view label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Read => "Read",
				Enum::Seek => "Seek",
				Enum::Stream => "Stream",
				Enum::Window => "Window",
				Enum::Ring => "Ring",
				Enum::Slice => "Slice",
			}
		}
	}
}

/// Closed store family.
pub mod NoticeStoreKind {
	/// Backing store of a Notice collection.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Vec, Ring, Bytes, Columnar, Redb, Mmap, Stream, Shard }

	impl Enum {
		/// Every store in stable order.
		pub const ALL: &[Enum] = &[Enum::Vec, Enum::Ring, Enum::Bytes, Enum::Columnar, Enum::Redb, Enum::Mmap, Enum::Stream, Enum::Shard];

		/// Canonical store label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Vec => "Vec",
				Enum::Ring => "Ring",
				Enum::Bytes => "Bytes",
				Enum::Columnar => "Columnar",
				Enum::Redb => "Redb",
				Enum::Mmap => "Mmap",
				Enum::Stream => "Stream",
				Enum::Shard => "Shard",
			}
		}
	}
}

/// Closed layout family.
pub mod NoticeLayoutKind {
	/// Memory layout of a Notice collection.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Row, Columnar, Packed, Sparse, Tiled, Tree, Graph, Index }

	impl Enum {
		/// Every layout in stable order.
		pub const ALL: &[Enum] = &[Enum::Row, Enum::Columnar, Enum::Packed, Enum::Sparse, Enum::Tiled, Enum::Tree, Enum::Graph, Enum::Index];

		/// Canonical layout label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Row => "Row",
				Enum::Columnar => "Columnar",
				Enum::Packed => "Packed",
				Enum::Sparse => "Sparse",
				Enum::Tiled => "Tiled",
				Enum::Tree => "Tree",
				Enum::Graph => "Graph",
				Enum::Index => "Index",
			}
		}
	}
}

/// Closed wire family.
pub mod NoticeWireKind {
	/// Wire carrier of one Notice row.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum { Identity, HostedBoundary, CrossLanguage, Compressed, Wire, Disk }

	impl Enum {
		/// Every wire in stable order.
		pub const ALL: &[Enum] = &[Enum::Identity, Enum::HostedBoundary, Enum::CrossLanguage, Enum::Compressed, Enum::Wire, Enum::Disk];

		/// Canonical wire label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Identity => "Identity",
				Enum::HostedBoundary => "HostedBoundary",
				Enum::CrossLanguage => "CrossLanguage",
				Enum::Compressed => "Compressed",
				Enum::Wire => "Wire",
				Enum::Disk => "Disk",
			}
		}
	}
}

/// Closed pattern family shared by Notice rows and channels.
pub mod NoticePatternKind {
	/// Pattern of one typed surface/channel member.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
		RequestResponse,
		Notification,
		Stream,
		ProviderRegistration,
		ObjectHandle,
		StateSnapshot,
		Effect,
		Callback,
		Command,
		WebviewMessage,
		ExternalProtocol,
		Derivation,
		Local,
		Composition,
	}

	impl Enum {
		/// Every pattern in stable order.
		pub const ALL: &[Enum] = &[
			Enum::RequestResponse,
			Enum::Notification,
			Enum::Stream,
			Enum::ProviderRegistration,
			Enum::ObjectHandle,
			Enum::StateSnapshot,
			Enum::Effect,
			Enum::Callback,
			Enum::Command,
			Enum::WebviewMessage,
			Enum::ExternalProtocol,
			Enum::Derivation,
			Enum::Local,
			Enum::Composition,
		];

		/// Canonical pattern label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::RequestResponse => "RequestResponse",
				Enum::Notification => "Notification",
				Enum::Stream => "Stream",
				Enum::ProviderRegistration => "ProviderRegistration",
				Enum::ObjectHandle => "ObjectHandle",
				Enum::StateSnapshot => "StateSnapshot",
				Enum::Effect => "Effect",
				Enum::Callback => "Callback",
				Enum::Command => "Command",
				Enum::WebviewMessage => "WebviewMessage",
				Enum::ExternalProtocol => "ExternalProtocol",
				Enum::Derivation => "Derivation",
				Enum::Local => "Local",
				Enum::Composition => "Composition",
			}
		}
	}
}

/// Marker subject for one upstream fact row Notice.
#[derive(Debug, Clone, Copy, Default)]
pub struct FactSubject;
impl crate::Notice::Kind for FactSubject {
	type Body = crate::Notice::NoticeRow;
	type Status = crate::Notice::NoticeStatus::Enum;
	type Authority = String;
	type Rule = String;
	type Origin = String;
	type Measure = String;
	type Context = String;
	type Link = String;
	type Ability = String;
	type View = String;
	type Store = String;
	type Layout = String;
	type Wire = String;
	type Shape = String;
	type Channel = crate::Notice::Channel;
	const Name: &'static str = "Fact";
}
/// Typed fact row alias.
pub type Fact = crate::Notice::NoticeRow;
/// Typed upstream fact alias.
pub type Upstream = crate::Notice::NoticeRow;

/// Marker subject for one platform signature Notice.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlatformSignatureSubject;
impl crate::Notice::Kind for PlatformSignatureSubject {
	type Body = String;
	type Status = crate::Notice::NoticeStatus::Enum;
	type Authority = String;
	type Rule = String;
	type Origin = String;
	type Measure = String;
	type Context = String;
	type Link = String;
	type Ability = String;
	type View = String;
	type Store = String;
	type Layout = String;
	type Wire = String;
	type Shape = String;
	type Channel = crate::Notice::Channel;
	const Name: &'static str = "PlatformSignature";
}
/// One platform signature as the single generic Notice struct.
pub type PlatformSignature = crate::Notice::Notice<PlatformSignatureSubject>;

/// Marker subject for one update signature Notice.
#[derive(Debug, Clone, Copy, Default)]
pub struct UpdateSignatureSubject;
impl crate::Notice::Kind for UpdateSignatureSubject {
	type Body = String;
	type Status = crate::Notice::NoticeStatus::Enum;
	type Authority = String;
	type Rule = String;
	type Origin = String;
	type Measure = String;
	type Context = String;
	type Link = String;
	type Ability = String;
	type View = String;
	type Store = String;
	type Layout = String;
	type Wire = String;
	type Shape = String;
	type Channel = crate::Notice::Channel;
	const Name: &'static str = "UpdateSignature";
}
/// One update signature as the single generic Notice struct.
pub type UpdateSignature = crate::Notice::Notice<UpdateSignatureSubject>;

/// Compatibility alias: `NoticeCatalog` is `Notice<CatalogKind>`.
pub type NoticeCatalog = crate::Notice::Catalog;
/// Compatibility alias: `NoticeBuffer` is `Notice<BufferKind>`.
pub type NoticeBuffer = crate::Notice::Buffer;
/// Compatibility alias: `NoticeKnowledge` is `Notice<KnowledgeKind>`.
pub type NoticeKnowledge = crate::Notice::Knowledge;
/// Compatibility alias: `NoticeGraph` is `Notice<GraphKind>`.
pub type NoticeGraph = crate::Notice::Graph;
/// Compatibility alias: `NoticeComposition` is `Notice<CompositionKind>`.
pub type NoticeComposition = crate::Notice::Composition;
/// Compatibility alias: `NoticeProcess` is `Notice<ProcessKind>`.
pub type NoticeProcess = crate::Notice::Process;
/// Typed set of Notice rows.
pub type NoticeSet = Vec<crate::Notice::NoticeRow>;
/// Typed list of Notice rows.
pub type NoticeList = Vec<crate::Notice::NoticeRow>;
/// Typed pipeline of Notice rows.
pub type NoticePipeline = Vec<crate::Notice::NoticeRow>;
/// Typed single Notice row.
pub type NoticeAny = crate::Notice::NoticeRow;
/// Typed either view over two Notice row types.
pub type NoticeEither<A, B> = Result<A, B>;
/// Typed tuple of two Notice row types.
pub type NoticeTuple<A, B> = (A, B);

/// Visitor over Notice rows.
pub trait NoticeVisitor {
	/// Visit one Notice row.
	fn Visit(&mut self, Row: &crate::Notice::NoticeRow);
}

/// Gate over Notice rows.
pub trait NoticeGate {
	/// Check one Notice row.
	fn Check(&self, Row: &crate::Notice::NoticeRow) -> Result<(), String>;
}

/// Validator over a Notice row set.
pub trait NoticeValidator {
	/// Validate every Notice row.
	fn Validate(&self, Rows: &[crate::Notice::NoticeRow]) -> Result<(), String>;
}

/// Projection over Notice rows.
pub trait NoticeProjection {
	/// Project every Notice row to typed text.
	fn Project(&self, Rows: &[crate::Notice::NoticeRow]) -> String;
}

/// Typed view of one Composition Notice with its member rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeCompositionView {
	/// Composition Notice.
	pub Composition: crate::Notice::Composition,
	/// Member Notice rows.
	pub Members: Vec<crate::Notice::NoticeRow>,
}
pub use crate::Notice::{Channel, ChannelNotice, ChannelKindValue, ChannelSubject, NoticeChannel};
pub use crate::Notice::{FacetRow, Facets, IdentityFacet, FacetsFacet, MetadataFacet, LifecycleFacet, ObservationFacet, SecurityFacet, VersionFacet, PresentationFacet, TestEvidenceFacet, DeliveryFacet, ProcessFacet, NoFacets};
pub use crate::Notice::{CompositionFacet, KnowledgeFacet, BufferFacet, CompatibilityFacet, PerformanceFacet, LocalizationFacet, EnvironmentFacet, SessionFacet, AuditFacet, FeatureFacet, ConflictFacet, DiagnosticsFacet, ExtensionFacet, IdentityAccessFacet, ContainsLink, PartOfLink};
pub use crate::Surface::Graph::{Contains, PartOf};


/// Typed route/transport row of one channel Notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeChannelRoute {
	/// Channel identity.
	pub ChannelId: crate::Notice::ChannelId,
	/// Route identity.
	pub Route: crate::Notice::Route,
	/// Carrier kind.
	pub ChannelKind: crate::Notice::ChannelKind::Enum,
	/// Wire label.
	pub Wire: crate::Notice::Wire,
	/// Codec label.
	pub Codec: String,
}

/// Typed delivery row of one channel Notice (sequencing, retention, backpressure, ack/reply).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeChannelDelivery {
	/// Channel identity.
	pub ChannelId: crate::Notice::ChannelId,
	/// Sequence number.
	pub Sequence: crate::Notice::Sequence,
	/// Retention policy.
	pub Retention: crate::Notice::Retention,
	/// Backpressure policy.
	pub Backpressure: crate::Notice::Backpressure,
	/// Ack policy.
	pub Ack: crate::Notice::Ack,
	/// Reply policy.
	pub Reply: crate::Notice::Reply,
	/// Subscriber label.
	pub Subscriber: crate::Notice::Subscriber,
}

/// Gate over channel route rows.
pub trait NoticeChannelGate {
	/// Check one channel route row.
	fn Check(&self, Row: &NoticeChannelRoute) -> Result<(), String>;
}

/// Validator over channel route/delivery rows.
pub trait NoticeChannelValidator {
	/// Validate every channel route and delivery row.
	fn Validate(&self, Routes: &[NoticeChannelRoute], Deliveries: &[NoticeChannelDelivery]) -> Result<(), String>;
}


// ============================================================================
// Facet links over the core Notice facets (task-181/194 addendum)
// ============================================================================

/// Facet identity list carried by one Notice.
pub type NoticeFacets = Vec<crate::Notice::NoticeId>;

// Facet relation markers and links are the core `crate::Surface::Graph::{Contains, PartOf}`
// relation markers and `crate::Notice::{ContainsLink, PartOfLink}` aliases; no local copy.
