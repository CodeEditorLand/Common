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
//! - `StockChannel::Const` lists the stock main-process `registerChannel` names
//!   that have no Land wire owner, with their typed disable reason; the
//!   wire-ownership gate refuses any upstream channel that is neither a wire
//!   domain, an `Alias` key nor a row here.
//! - `DisabledWire::Const` lists the Land IPC wires Mountain explicitly does
//!   not serve, with their typed disable reason; the wire-ownership gate
//!   refuses an ack-only Mountain dispatch arm and emits one `Disabled`
//!   `WIRE_OWNERS` row per entry here (no hand no-op arm exists for a row).
//! - `Pinned::Const` lists the prefixes pinned to Mountain regardless of the
//!   configured capability tier; Wind's generated `ChannelRouteMountainOwned`
//!   mirror and Maintain's KnowledgeDCE `RouteDispatch` read this owner.
//! - `MUST` keep all four tables mirrored in
//!   `Element/Wind/Source/IPC/ChannelRouteMap.ts`; the mirror is generated from
//!   these tables by Maintain Codegen Sync and freshness-checked, so no
//!   source-text parity test is needed.
//!
//! ## Limits
//!
//! - Does not resolve a route; `ChannelRoute.ts` resolves renderer channels
//!   through the generated mirror.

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

/// `(Channel, Reason)` typed disable rows for stock main-process channels with
/// no Land wire owner.
#[path = "Route/StockChannel.rs"]
pub mod StockChannel;

/// `(Wire, Reason)` typed disable rows for Land IPC wires with no host action.
#[path = "Route/DisabledWire.rs"]
pub mod DisabledWire;

/// Channel prefixes pinned to Mountain regardless of the configured capability
/// tier.
#[path = "Route/Pinned.rs"]
pub mod Pinned;

/// Typed Link rows for every authored route metadata table.
pub fn Links() -> Vec<crate::Notice::LinkRow> {
	let mut Links: Vec<crate::Notice::LinkRow> = Vec::new();

	for (Channel, Prefix) in Alias::Const {
		Links.push(
			crate::Notice::Link::<crate::Notice::MapsTo>::New(
				(*Channel).to_string(),
				(*Prefix).to_string(),
				String::from("Alias"),
			)
			.Body,
		);
	}

	for Prefix in Predicate::Const {
		Links.push(
			crate::Notice::Link::<crate::Notice::Routes>::New(
				(*Prefix).to_string(),
				String::from("IPC"),
				String::from("Predicate"),
			)
			.Body,
		);
	}

	for (Prefix, Capability) in Tier::Const {
		Links.push(
			crate::Notice::Link::<crate::Notice::Provides>::New(
				(*Prefix).to_string(),
				(*Capability).to_string(),
				String::from("Tier"),
			)
			.Body,
		);
	}

	for (Channel, Kind, Owner) in Swallow::Const {
		Links.push(
			crate::Notice::Link::<crate::Notice::Supports>::New(
				(*Channel).to_string(),
				(*Owner).to_string(),
				(*Kind).to_string(),
			)
			.Body,
		);
	}

	for (Channel, Reason) in StockChannel::Const {
		Links.push(
			crate::Notice::Link::<crate::Notice::Describes>::New(
				(*Channel).to_string(),
				(*Reason).to_string(),
				String::from("StockChannel"),
			)
			.Body,
		);
	}

	for (Wire, Reason) in DisabledWire::Const {
		Links.push(
			crate::Notice::Link::<crate::Notice::Describes>::New(
				(*Wire).to_string(),
				(*Reason).to_string(),
				String::from("DisabledWire"),
			)
			.Body,
		);
	}

	for Prefix in Pinned::Const {
		Links.push(
			crate::Notice::Link::<crate::Notice::Guards>::New(
				(*Prefix).to_string(),
				String::from("Mountain"),
				String::from("Pinned"),
			)
			.Body,
		);
	}

	Links
}

/// One canonical Delivery `Facet` row per authored route metadata table row.
pub fn Facets() -> Vec<crate::Notice::Facet> {
	let mut Out: Vec<crate::Notice::Facet> = Vec::new();

	let mut Push = |Table: &str, Key: String, Value: String| {
		let Subject = format!("Route/{Table}/{Key}");

		let ID = format!("{Subject}/Delivery");

		Out.push(crate::Notice::Facet::From_Body(
			ID.clone(),
			crate::Notice::FacetRow::Struct {
				ID,
				Facet: crate::Notice::NoticeFacet::Enum::Delivery,
				Subject,
				Name: Table.to_string(),
				Value,
				Source: format!("Common::IPC::Channel::Route::{Table}"),
				Provenance: String::from("Common::IPC::Channel@1"),
				Weight: 1,
			},
		));
	};

	for (Channel, Prefix) in Alias::Const {
		Push("Alias", Channel.to_string(), format!("{Channel} -> {Prefix}"));
	}

	for Prefix in Predicate::Const {
		Push("Predicate", Prefix.to_string(), format!("{Prefix} -> IPC"));
	}

	for (Prefix, Capability) in Tier::Const {
		Push("Tier", Prefix.to_string(), format!("{Prefix} -> {Capability}"));
	}

	for (Channel, Kind, Owner) in Swallow::Const {
		Push(
			"Swallow",
			format!("{Channel}/{Owner}"),
			format!("{Channel} -> {Owner} ({Kind})"),
		);
	}

	for (Channel, Reason) in StockChannel::Const {
		Push(
			"StockChannel",
			Channel.to_string(),
			format!("{Channel}: {Reason}"),
		);
	}

	for (Wire, Reason) in DisabledWire::Const {
		Push("DisabledWire", Wire.to_string(), format!("{Wire}: {Reason}"));
	}

	for Prefix in Pinned::Const {
		Push("Pinned", Prefix.to_string(), format!("{Prefix} -> Mountain"));
	}

	Out
}

/// Contains `Link` rows linking each route Facet to its subject row identity.
pub fn Facet_Links() -> Vec<crate::Notice::Link<crate::Notice::Contains>> {
	Facets()
		.into_iter()
		.map(|Each| {
			crate::Notice::Link::<crate::Notice::Contains>::New(
				Each.Body.Subject.clone(),
				Each.Body.ID.clone(),
				String::from("Facet"),
			)
		})
		.collect()
}

pub use Alias::Const as Alias;
pub use Predicate::Const as Predicate;
pub use Tier::Const as Tier;
pub use Swallow::Const as Swallow;
pub use StockChannel::Const as StockChannel;
pub use Pinned::Const as Pinned;
