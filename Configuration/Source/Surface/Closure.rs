//! # Surface::Closure: reusable gap-closure operations over the one `Surface<P>` primitive
//!
//! ## Organization model (simple, powerful primitives)
//!
//! - One primitive: `Surface<P: SurfacePattern>` (with `Bridge<P: CommunicationPattern>`
//!   as its communication specialization) in `Surface::Runtime`.
//! - One data row: `Surface::Descriptor::Struct` (`SurfaceDescriptorRow` /
//!   `SurfaceUnit`; the canonical `SurfaceDescriptor` is its Notice wrapper). A
//!   capability gap is not a second table: it is one descriptor
//!   row whose Verified Contract Unit state is not yet `Verified`, or whose
//!   implementation is `Missing`, `Stub` or `FallbackOnly`. Explicitly disabled
//!   rows (`Implementation::Disabled`) are owned decisions reported separately.
//! - One generic operation set over the same primitive:
//!   `Operation::{Describe, Validate, Route, Execute, Verify, Project}` with
//!   closure-aware preconditions, built on the core `Surface<P>` methods.
//! - One gap expression path: `Describe::Row::<P>(Seed)` turns a new capability
//!   gap into a validated descriptor row for pattern `P`; the row's fields name
//!   the owner, codec, policy, provenance, source, weight and test/certificate
//!   anchors. Generated projections, handlers, tests and validators are produced
//!   by the existing owners (`DeriveTransport`, `CodegenTransport`, `Validate`)
//!   from the same row set; no gap gets its own framework.
//! - One closure plan derived from the row fields: `Plan::{Classify, Steps, Of,
//!   Collect}` computes the ordered steps `Describe -> Own -> Implement -> Reach
//!   -> Verify` from the row's `State`, `Implementation` and `Verification`
//!   (never from a hand-maintained gap list).
//! - One conformance surface: `Conform::{Descriptor, Rows, Coverage}` enforces
//!   upstream-derived `Source`, concrete `Tests`/`Certificate` anchors, explicit
//!   disable decisions and exactly-one-row coverage of required boundary members.
//! - One measurement: `Report::Struct::Of(Rows)` aggregates closed, disabled and
//!   open gaps by gap kind, owner and pattern plus the weighted support score from
//!   `Surface::Measurement`; `Project::Rows(Rows, Selector)` projects a filtered,
//!   canonically ordered subset for any profile/variant selector.
//!
//! ## Limits
//!
//! - Pure row operations over the shared `Surface` core; derivation of rows from
//!   upstream VS Code facts stays in `DeriveTransport`/`CodegenTransport`, and
//!   runtime transport/dispatch stays with the owning Elements and Hosted
//!   primitives. No I/O, no persistence, no second descriptor table.

pub mod Conform;

pub mod Describe;

pub mod Graph;

pub mod Operation;

pub mod Plan;

pub mod Project;

pub mod Report;

#[cfg(test)]
#[path = "Closure/Test.rs"]
mod Test;

/// Notice compatibility alias: closure Gap is Notice<GapKind> (task-198).
pub type NoticeGap = crate::Notice::Gap;
