//! # Common::Surface: the canonical Surface/Bridge framework core
//!
//! ## Contract
//!
//! - `Kind::Enum` (`SurfaceKind`) is the closed taxonomy of typed VS Code
//!   surfaces: `ExtensionAPI`, `MainThreadProtocol`, `HostBoundaryIPC`,
//!   `WorkbenchService`, `Contribution`, `Provider`, `ObjectHandle`, `State`,
//!   `Effect`, `UserInterfaceLocalOnly`, `BuildDerivation`, `ExternalProtocol`.
//! - `Pattern::Enum` is the closed pattern set (`RequestResponse`,
//!   `Notification`, `Event`, `Stream`, `ProviderRegistration`, `ObjectHandle`,
//!   `StateSnapshot`, `Effect`, `Callback`, `Command`, `WebviewMessage`,
//!   `ExternalProtocol`, `Derivation`, `LocalOnly`).
//! - `Pattern::SurfacePattern` is the one generic contract trait with
//!   associated `Request`, `Response`, `Event`, `StreamItem`, `Handle`, `Key`,
//!   `Value`, `Arguments` and `Result` types; `Pattern::CommunicationPattern`
//!   is its communication specialization and every pattern marker implements
//!   the same primitive.
//! - `SurfaceDescriptor` is the canonical `Notice<SurfaceKind>` wrapper from
//!   `Common::Notice`; `Descriptor::Struct` (`SurfaceDescriptorRow` /
//!   `SurfaceUnit` / `FunctionalityUnit`) is the data row: typed address, type
//!   signature, owner, policy, provenance, measurement and verified-contract
//!   state. `TypeShapeRow` and `GapRow` name the canonical row bodies.
//! - `State::{Lifecycle, Implementation, Verification}` carry the
//!   Verified Contract Unit state, implementation kind and verification level
//!   with portable scores.
//! - `Measurement::Struct` counts rows by kind/pattern/family/owner/state and
//!   computes the weighted support score; `Disabled` is reported separately
//!   from `Missing`/`Stub`.
//! - `Runtime::{Surface, Bridge, Codec, OwnerGate, Router, EffectLedger, Gate,
//!   JsonCodec}` is the one generic factory and its primitives: `Surface<P>`
//!   is the single primitive with `Describe`/`Validate`/`Route`/`Execute`/
//!   `Verify`/`Project`; `Bridge<P>` is its communication specialization.
//! - `Validate` owns the row, uniqueness and coverage checks the validator
//!   and gate call; no parallel descriptor table exists.
//! - `Closure` owns the reusable gap-closure operations over the same row:
//!   `Describe::Row::<P>`, `Plan::{Classify, Steps, Of, Collect}`, `Conform::{
//!   Descriptor, Rows, Coverage}`, `Operation::{Describe, Validate, Route,
//!   Execute, Verify, Project}`, `Report::Struct::Of`, `Project::{Selector,
//!   Rows, Surface}` and `Graph::{Build, Validate, Verify, Measure, Evaluate,
//!   Compose, Describe}` over the universal contract graph.
//!
//! ## Limits
//!
//! - Declaration, derivation and static validation only; runtime transport
//!   and dispatch remain with the owning Elements and Hosted primitives.
//! - No generator lives here: `DeriveTransport::Transport::Project::SurfaceDescriptor`
//!   derives the rows from the existing transport model, Store::Upstream
//!   facts and Store::Derived rows, and `CodegenTransport::Output::Transport::Fn`
//!   emits the typed Rust/TS projections and `Store::Derived::SurfaceDescriptor`
//!   rows.

pub mod Closure;

pub mod Descriptor;

/// The universal typed contract/relation graph: Node<K: Kind>/Contract<K>,
/// Edge<R: Relation>, closed NodeKind/RelationKind families, Graph<K, R> with
/// Describe/Validate/Transform/Verify/Measure/Compose and Evaluate; Surface<P>,
/// Bridge<P> and Descriptor::Struct are specializations of it.
pub mod Graph;

pub mod Kind;

pub mod Measurement;

pub mod Pattern;

pub mod Runtime;

pub mod Schema;

pub mod State;

pub mod TypeShape;

pub mod Validate;

#[cfg(test)]
#[path = "Surface/Test.rs"]
mod Test;

pub use crate::Notice::SurfaceDescriptor;
pub use Descriptor::Struct as SurfaceDescriptorRow;
pub use Descriptor::Struct as SurfaceUnit;
pub use Descriptor::Struct as FunctionalityUnit;
pub use Schema::{GapRow, TypeShapeRow};
pub use Kind::Enum as SurfaceKind;
pub use Measurement::Struct as SurfaceMeasurement;
pub use Pattern::Enum as SurfacePatternKind;
pub use Pattern::{CommunicationPattern, SurfacePattern};
pub use Runtime::{Bridge, Surface, Surface as SurfaceContract};
pub use crate::Runtime::Surface::{Identity, Path};
pub use Schema::{Catalog, Contract as SurfaceContractTrait, Fact, Instance, Knowledge, Role as SurfaceRoleTrait, Schema as SurfaceSchemaTrait, Specialization};
pub use State::{Implementation, Lifecycle, Verification};
