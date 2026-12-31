//! # IPC::Channel::Route: route metadata for the IPC channel-route resolver
//!
//! ## Contract
//!
//! - `Alias::Const` maps a VS Code IPC channel id to a Mountain wire prefix
//!   that differs from the channel id.
//! - `Predicate::Const` names prefixes Mountain matches with a
//!   `starts_with("prefix:")` predicate instead of a literal wire.
//! - `Tier::Const` maps a route prefix to the tier capability
//!   (`Tier<Capability>`) that governs its IPC family.
//! - `Swallow::Const` lists the `(Channel, Kind, Owner)` provider policy rows:
//!   `Kind` is `Native` (swallow to `Owner`) or `Discard`; `Derive::Provider`
//!   turns these rows into the store's provider defaults.
//! - `StockChannel::Const` lists the stock main-process `registerChannel`
//!   names that have no Land wire owner, with their typed disable reason; the
//!   wire-ownership gate refuses any upstream channel that is neither a wire
//!   domain, an `Alias` key nor a row here.
//! - `Pinned::Const` lists the prefixes pinned to Mountain regardless of the
//!   configured capability tier; Wind's generated `ChannelRouteMountainOwned`
//!   mirror and Maintain's KnowledgeDCE `RouteDispatch` read this owner.
//! - `MUST` keep all four tables mirrored in
//!   `Element/Wind/Source/IPC/ChannelRouteMap.ts` (mechanism:
//!   `RouteMirrorAgrees` test).
//!
//! ## Limits
//!
//! - Does not resolve a route; `ChannelRoute.ts` resolves renderer channels
//!   through the mirror. A standalone Common checkout reports `NotEvaluated`
//!   instead of agreement.

/// Channel ids whose Mountain wire prefix differs from the channel id.
#[path = "Route/Alias.rs"]
pub mod Alias;

/// Prefixes served by a `starts_with("prefix:")` predicate.
#[path = "Route/Predicate.rs"]
pub mod Predicate;

/// Prefixes whose IPC family is governed by a tier capability.
#[path = "Route/Tier.rs"]
pub mod Tier;

/// `(Channel, Kind, Owner)` provider policy rows.
#[path = "Route/Swallow.rs"]
pub mod Swallow;

/// `(Channel, Reason)` typed disable rows for stock main-process channels with no Land wire owner.
#[path = "Route/StockChannel.rs"]
pub mod StockChannel;

/// Channel prefixes pinned to Mountain regardless of the configured capability tier.
#[path = "Route/Pinned.rs"]
pub mod Pinned;

pub use Alias::Const as Alias;
pub use Predicate::Const as Predicate;
pub use Tier::Const as Tier;
pub use Swallow::Const as Swallow;
pub use StockChannel::Const as StockChannel;
pub use Pinned::Const as Pinned;
