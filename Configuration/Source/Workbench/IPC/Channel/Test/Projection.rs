//! # IPC::Channel::Test::Projection: behavior tests for the canonical IPC Channel/Route/SkyEvent Container projections
//!
//! Behavior tests for the canonical IPC Channel/Route/SkyEvent Container
//! projections.

#[test]
fn Channel_Rows_Match_Authored_Wire_Set() {
	let Rows = super::super::Rows();

	assert_eq!(
		Rows.len(),
		super::super::Enum::All().len(),
		"one canonical row per authored channel wire"
	);

	let mut Seen = std::collections::BTreeSet::new();

	for (Row, Variant) in Rows.iter().zip(super::super::Enum::All()) {
		assert_eq!(
			Row.Body.Wire,
			Variant.AsStr(),
			"row wire equals the authored wire"
		);

		assert_eq!(
			Row.Body.ChannelKind,
			crate::Notice::ChannelKind::Enum::WindIpc
		);

		assert_eq!(Row.Body.ChannelID, Variant.AsStr());

		assert!(
			Row.Validate().is_ok(),
			"canonical channel row validates through its Kind hook"
		);

		assert!(
			Seen.insert(Row.NoticeID.clone()),
			"channel row identities are unique"
		);
	}
}

#[test]
fn SkyEvent_Rows_Use_SkyEvent_Kind_And_Wires() {
	let Rows = super::super::super::SkyEvent::Rows();

	assert_eq!(
		Rows.len(),
		super::super::super::SkyEvent::Enum::All().len(),
		"one canonical row per authored Sky event wire"
	);

	let mut Seen = std::collections::BTreeSet::new();

	for (Row, Variant) in
		Rows.iter().zip(super::super::super::SkyEvent::Enum::All())
	{
		assert_eq!(Row.Body.Wire, Variant.AsStr());

		assert_eq!(
			Row.Body.ChannelKind,
			crate::Notice::ChannelKind::Enum::SkyEvent
		);

		assert!(Row.Validate().is_ok());

		assert!(
			Seen.insert(Row.NoticeID.clone()),
			"sky event row identities are unique"
		);
	}
}

#[test]
fn Route_Links_And_Facets_Match_Authored_Tables() {
	let Expected = super::super::Route::Alias.len()
		+ super::super::Route::Predicate.len()
		+ super::super::Route::Tier.len()
		+ super::super::Route::Swallow.len()
		+ super::super::Route::StockChannel.len()
		+ super::super::Route::DisabledWire::Const.len()
		+ super::super::Route::Pinned.len();

	let Links = super::super::Route::Links();

	assert_eq!(
		Links.len(),
		Expected,
		"one typed Link row per authored route table row"
	);

	assert!(Links.iter().all(|Each| {
		!Each.From.is_empty() && !Each.To.is_empty() && !Each.Label.is_empty()
	}));

	let Facets = super::super::Route::Facets();

	assert_eq!(
		Facets.len(),
		Expected,
		"one Delivery Facet per authored route table row"
	);

	for Facet in &Facets {
		assert!(
			crate::Surface::Facet::Validate(Facet).is_ok(),
			"route facet validates against the closed facet family"
		);
	}

	let Facet_Links = super::super::Route::Facet_Links();

	assert_eq!(Facet_Links.len(), Facets.len());

	assert!(Facet_Links.iter().all(|Each| {
		Each.Body.Relation == crate::Notice::RelationKind::Enum::Contains
	}));
}

#[test]
fn Graph_Validates_And_Is_Acyclic() {
	let Graph = super::super::Graph();

	assert!(
		Graph.Validate().is_ok(),
		"ContainerGraph resolves every link endpoint"
	);

	assert!(Graph.Is_Acyclic(), "Contains/PartOf links must stay acyclic");

	assert!(
		Graph.Links.len()
			>= super::super::Route::Links().len()
				+ super::super::Route::Facet_Links().len()
	);

	assert!(
		Graph.Containers.len()
			>= super::super::Rows().len()
				+ super::super::super::SkyEvent::Rows().len()
	);
}

#[test]
fn Type_Registry_Views_Every_Channel_And_SkyEvent_Row() {
	let Registry = super::super::Type_Registry();

	assert_eq!(
		Registry.Len(),
		super::super::Rows().len()
			+ super::super::super::SkyEvent::Rows().len(),
		"one TypeDescriptor per canonical channel row"
	);

	assert!(Registry.Validate().is_ok(), "registry view validates");

	for Row in super::super::Rows()
		.into_iter()
		.chain(super::super::super::SkyEvent::Rows())
	{
		assert!(
			Registry.Contains(&Row.NoticeID),
			"registry carries the row identity"
		);
	}
}

#[test]
fn Negative_Control_Unknown_Wire_Is_Refused() {
	use std::str::FromStr;

	assert!(super::super::Enum::from_str("mountain://nope").is_err());

	assert!(
		super::super::super::SkyEvent::Enum::from_str("mountain://nope")
			.is_err()
	);
}
