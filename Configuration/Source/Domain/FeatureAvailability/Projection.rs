//! # FeatureAvailability::Projection: Container/Carrier projection of the availability vocabulary
//!
//! ## Contract
//!
//! - `Rows()` projects every `Availability` state into one canonical
//!   `Notice<StateKind>` Container row (`crate::Notice::State`) with a typed
//!   descriptor body: ID `FeatureAvailability:<Key>`, Kind `State`, Pattern
//!   `StateSnapshot`, Shape `FeatureAvailability`, Member `<Key>`, Source
//!   `Common::Domain::FeatureAvailability::Availability`.
//! - `Row(Value)` builds the one row for a state; `Graph()` returns one
//!   `ContainerGraph` over the rows plus `MapsTo` links from every fallback
//!   state (`Is_Fallback`) to `Degraded`.
//! - The projection derives only from `Availability::ALL`; there is no parallel
//!   hand table.
//!
//! ## Limits
//!
//! - Pure projection: no environment reads, no I/O; callers that need the
//!   vocabulary read `Availability` directly or through these Container rows.

/// One canonical `Notice<StateKind>` Container row per availability state.
pub fn Rows() -> Vec<crate::Notice::State> {
	super::Availability::Availability::ALL
		.iter()
		.map(|Each| Row(*Each))
		.collect()
}

/// Builds the canonical `Notice<StateKind>` row for one availability state.
pub fn Row(Value: super::Availability::Availability) -> crate::Notice::State {
	let ID = format!("FeatureAvailability:{}", Value.Key());

	let Body = crate::Surface::Descriptor::Struct {
		ID: ID.clone(),

		Kind: crate::Surface::Kind::Enum::State,

		Pattern: crate::Surface::Pattern::Enum::StateSnapshot,

		Shape: String::from("FeatureAvailability"),

		Member: Value.Key().to_string(),

		TypeSignature: String::from("Availability"),

		Direction: String::from("Local"),

		Request: String::new(),

		Response: String::new(),

		Event: String::new(),

		Stream: String::new(),

		Handle: String::new(),

		Key: String::new(),

		Codec: String::from("None"),

		Owner: String::from("Common"),

		ReplyPolicy: String::from("None"),

		EffectPolicy: String::from("None"),

		Guard: String::from("None"),

		SessionScope: String::from("Stateless"),

		Capability: String::new(),

		Tier: String::from("Stock"),

		Provenance: String::from("Common::Domain::FeatureAvailability@1"),

		Certificate: String::new(),

		Tests: String::new(),

		Family: String::from("FeatureAvailability"),

		Source: String::from(
			"Common::Domain::FeatureAvailability::Availability",
		),

		State: crate::Notice::NoticeStatus::Enum::Verified,

		Implementation: crate::Surface::State::Implementation::Enum::Native,

		Verification: crate::Surface::State::Verification::Enum::Static,

		Weight: 1,

		Tile: String::new(),

		Match: String::new(),

		Provider: String::from("Native"),

		RowState: String::from("Descriptor"),
	};

	crate::Notice::State::From_Body(ID, Body)
}

/// One ContainerGraph over the availability rows and their fallback relations.
pub fn Graph() -> crate::Notice::ContainerGraph {
	let mut Graph = crate::Notice::ContainerGraph::New();

	for Each in Rows() {
		Graph.Containers.push(crate::Notice::ContainerRef::Resolved(
			Each.NoticeID.clone(),
			String::from("State"),
		));
	}

	for Each in super::Availability::Availability::ALL {
		if Each.Is_Fallback() {
			Graph.Links.push(
				crate::Notice::Link::<crate::Notice::MapsTo>::New(
					format!("FeatureAvailability:{}", Each.Key()),
					String::from("FeatureAvailability:Degraded"),
					String::from("Fallback"),
				)
				.Body,
			);
		}
	}

	Graph
}
