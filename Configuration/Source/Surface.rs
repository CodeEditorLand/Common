//! # Common::Surface: thin domain namespace for `Notice<SurfaceKind>`
//!
//! ## Contract
//!
//! - Surface is not a parallel root: the canonical row is
//!   `SurfaceDescriptor = Notice<SurfaceKind>` (`crate::Notice`), and `Surface`
//!   owns only the SurfaceKind domain: closed `Kind::Enum` (12 surface kinds),
//!   `Descriptor::Struct` body row (typed address, signature, owner, policy,
//!   provenance, measurement and Verified Contract Unit state), `Pattern::Enum`
//!   with `SurfacePattern`/`CommunicationPattern`, `State::{Lifecycle =
//!   NoticeStatus::Enum, Implementation, Verification}`, `Validate` (row,
//!   uniqueness, coverage and `Conform`), `Measurement` (aggregate over the
//!   canonical `Notice::ContainerMeasure`), `Runtime::{Surface<P>, Bridge<P>, ...}`
//!   and the folded domain modules below.
//! - Folded domain modules (one owner each, all over `Notice<SurfaceKind>` rows):
//!   `Descriptor` (body row + gap `Seed`/`Row<P>`), `Gap` (gap classification,
//!   closure steps and `Gap::Graph` over core `Notice::Link<R>`), `TypeShape`
//!   (single TypeShape owner: rich row model + `Description` self-description +
//!   `Fact` shape facts), `Facet` (core Notice facet projection), `Channel`
//!   (core Notice channel label families + projection), `Mapping` (pattern
//!   specialization rows), `Project`, `Operation`, `Report`, `Process`,
//!   `Knowledge`, `Effect`.
//! - Core primitives are re-exported from `crate::Notice`: `Notice<Subject:
//!   Kind>`/`Container<Subject: Kind>`, `Row<Subject>`, `Link<R>`/`Edge<R>`,
//!   `RelationKind` + markers, `NodeKind`, `Facet`/`Facets`, `Channel`,
//!   `Placeholder`, `ContainerCount`/`ContainerWeight`/`ContainerMeasure` and
//!   `SurfaceDescriptor`. `Surface::Graph`, `Surface::Schema`, `Surface::Closure`
//!   and `Common::SurfaceTaxonomy` are deleted (no parallel owner or shim).
//! - `Closure` operations are folded: conformance -> `Validate::Conform`; gap
//!   plan -> `Gap`; descriptor seed -> `Descriptor`; projection -> `Project`;
//!   operations -> `Operation`; report -> `Report`; graph -> `Gap::Graph`.
//!
//! ## Limits
//!
//! - Declaration, derivation and static validation only; runtime transport and
//!   dispatch remain with the owning Elements and Hosted primitives.

pub mod Channel;

pub mod Descriptor;

pub mod Effect;

pub mod Facet;

pub mod Functionality;

pub mod Gap;

pub mod Inventory;

pub mod Kind;

pub mod Knowledge;

pub mod Mapping;

pub mod Measurement;

pub mod Operation;

pub mod Pattern;

pub mod Process;

pub mod Project;

pub mod Report;

pub mod Runtime;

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
pub use Kind::Enum as SurfaceKind;
pub use Measurement::Struct as SurfaceMeasurement;
pub use Pattern::Enum as SurfacePatternKind;
pub use Pattern::{CommunicationPattern, SurfacePattern};
pub use Runtime::{Bridge, Surface, Surface as SurfaceContract};
pub use crate::Runtime::Surface::{Identity, Path};
pub use State::{Implementation, Lifecycle, Verification};
