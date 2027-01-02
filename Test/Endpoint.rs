//! # Common::Test::Endpoint: the fixed endpoint table and override resolver
//!
//! ## Contract
//!
//! - The authored table MUST pass validation and carry the fixed defaults.
//! - Validation MUST refuse duplicate services, duplicate bindings and
//!   duplicate overrides/aliases.
//! - Resolution MUST prefer the primary override, then aliases, fall back to
//!   the default and refuse invalid or unknown values.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

fn Row_Of(
	Service: &str,

	Port: u16,

	Override: &str,

	Aliases: &'static [&'static str],
) -> Row {
	Row {
		Service: Box::leak(Service.to_string().into_boxed_str()),

		DefaultPort: Port,

		Host: "127.0.0.1",

		EnvironmentOverride: Box::leak(Override.to_string().into_boxed_str()),

		Aliases,

		Protocol: "gRPC",

		Owner: "Test",
	}
}

#[test]
fn Authored_Table_Is_Valid_And_Carries_The_Fixed_Defaults() {
	assert_eq!(Validate::Fn(Table::Rows), Ok(()));

	let Ports: Vec<u16> =
		Table::Rows.iter().map(|Each| Each.DefaultPort).collect();

	assert_eq!(
		Ports,
		vec![50051, 50052, 50053, 50050, 5051, 5052, 9222, 5380]
	);

	assert!(Table::Rows.iter().all(|Each| !Each.Host.is_empty()));

	assert!(Table::Rows.iter().all(|Each| !Each.Protocol.is_empty()));

	assert!(Table::Rows.iter().all(|Each| !Each.Owner.is_empty()));
}

#[test]
fn Duplicate_Binding_And_Override_Are_Refused() {
	let Binding = [
		Row_Of("A", 50051, "LAND_A_PORT", &[]),
		Row_Of("B", 50051, "LAND_B_PORT", &[]),
	];

	assert_eq!(Validate::Fn(&Binding), Err(Error::Duplicate_Binding(50051)));

	let Override = [
		Row_Of("A", 50051, "LAND_A_PORT", &["LAND_SHARED_PORT"]),
		Row_Of("B", 50052, "LAND_SHARED_PORT", &[]),
	];

	assert_eq!(
		Validate::Fn(&Override),
		Err(Error::Duplicate_Override("LAND_SHARED_PORT".to_string()))
	);

	let Service = [
		Row_Of("A", 50051, "LAND_A_PORT", &[]),
		Row_Of("A", 50052, "LAND_B_PORT", &[]),
	];

	assert_eq!(
		Validate::Fn(&Service),
		Err(Error::Duplicate_Service("A".to_string()))
	);
}

#[test]
fn Resolve_Prefers_Primary_Then_Alias_Then_Default() {
	let Unset = |_: &str| None;

	assert_eq!(Resolve::Fn(Table::Rows, "MountaingRPC", Unset), Ok(50051));

	assert_eq!(Resolve::Fn(Table::Rows, "CocoongRPC", Unset), Ok(50052));

	assert_eq!(
		Resolve::Fn(Table::Rows, "MountainDebugREPLProbe", Unset),
		Ok(5052)
	);

	assert_eq!(Resolve::Fn(Table::Rows, "WebView2CDP", Unset), Ok(9222));

	let CDP = |Name: &str| (Name == "CdpPort").then(|| "9333".to_string());

	assert_eq!(Resolve::Fn(Table::Rows, "WebView2CDP", CDP), Ok(9333));

	let Primary = |Name: &str| {
		(Name == "NetworkMountainPort").then(|| "51051".to_string())
	};

	assert_eq!(Resolve::Fn(Table::Rows, "MountaingRPC", Primary), Ok(51051));

	let Alias = |Name: &str| {
		(Name == "MOUNTAIN_GRPC_PORT").then(|| " 51052 ".to_string())
	};

	assert_eq!(Resolve::Fn(Table::Rows, "MountaingRPC", Alias), Ok(51052));

	let Runtime =
		|Name: &str| (Name == "COCOON_GRPC_PORT").then(|| "51053".to_string());

	assert_eq!(Resolve::Fn(Table::Rows, "CocoongRPC", Runtime), Ok(51053));
}

#[test]
fn MistDNS_Row_Carries_The_Loopback_Default_And_Declared_Override() {
	let Row = Table::Rows
		.iter()
		.find(|Each| Each.Service == "MistDNS")
		.expect("MistDNS row");

	assert_eq!(Row.DefaultPort, 5380);

	assert_eq!(Row.Host, "127.0.0.1");

	assert_eq!(Row.EnvironmentOverride, "MistDNSPort");

	assert_eq!(Row.Protocol, "DNS");

	assert_eq!(Row.Owner, "Mist/Mountain");

	let Unset = |_: &str| None;

	assert_eq!(Resolve::Fn(Table::Rows, "MistDNS", Unset), Ok(5380));

	let Override =
		|Name: &str| (Name == "MistDNSPort").then(|| "5381".to_string());

	assert_eq!(Resolve::Fn(Table::Rows, "MistDNS", Override), Ok(5381));

	let Invalid =
		|Name: &str| (Name == "MistDNSPort").then(|| "Enabled".to_string());

	assert!(matches!(
		Resolve::Fn(Table::Rows, "MistDNS", Invalid),
		Err(Error::Invalid_Override(_))
	));

	let Duplicate = [
		Row_Of("MistDNS", 5380, "MistDNSPort", &[]),
		Row_Of("OtherDNS", 5380, "OtherDNSPort", &[]),
	];

	assert_eq!(
		Validate::Fn(&Duplicate),
		Err(Error::Duplicate_Binding(5380))
	);
}

#[test]
fn Resolve_Refuses_Invalid_Overrides_And_Unknown_Services() {
	let Invalid = |_: &str| Some("not-a-port".to_string());

	assert_eq!(
		Resolve::Fn(Table::Rows, "MountaingRPC", Invalid),
		Err(Error::Invalid_Override(
			"NetworkMountainPort=not-a-port".to_string()
		))
	);

	let Zero = |_: &str| Some("0".to_string());

	assert!(matches!(
		Resolve::Fn(Table::Rows, "CocoongRPC", Zero),
		Err(Error::Invalid_Override(_))
	));

	let Unset = |_: &str| None;

	assert_eq!(
		Resolve::Fn(Table::Rows, "Missing", Unset),
		Err(Error::Unknown_Service("Missing".to_string()))
	);
}

use Common::Endpoint::{
	Error::EndpointErrorEnum as Error,
	Resolve,
	Row::Row,
	Table,
	Validate,
};
