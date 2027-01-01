//! # Common::Test::TypeSystem::NoticeStatus_Is_Closed_Lifecycle_With_Absence_States: status algebra contract
//!
//! ## Contract
//!
//! - Every status label round-trips through `From_Str`; unknown/empty labels
//!   refuse (L7: absence is explicit, never a fallback).
//! - Labels are unique across the closed lifecycle.
//! - Verified scores highest; Missing and Disabled score zero; Stub and
//!   FallbackOnly are explicit non-verified states below Verified.
//! - The default status is Declared.

use std::collections::BTreeSet;

use Common::Notice::NoticeStatus;

#[test]
fn Fn() {

	let mut Labels = BTreeSet::new();

	for Status in NoticeStatus::Enum::ALL {
		assert_eq!(
			NoticeStatus::Enum::From_Str(Status.As_Str()),

			Some(*Status)
		);

		assert!(
			Labels.insert(Status.As_Str()),

			"status label {} must be unique",

			Status.As_Str()
		);
	}

	assert_eq!(NoticeStatus::Enum::From_Str(""), None);

	assert_eq!(NoticeStatus::Enum::From_Str("Unknown"), None);

	assert_eq!(NoticeStatus::Enum::From_Str("Missing "), None);

	assert_eq!(NoticeStatus::Enum::default(), NoticeStatus::Enum::Declared);

	assert_eq!(NoticeStatus::Enum::Missing.Score(), 0);

	assert_eq!(NoticeStatus::Enum::Disabled.Score(), 0);

	assert!(NoticeStatus::Enum::Stub.Score() > 0);

	assert!(
		NoticeStatus::Enum::Stub.Score()
			< NoticeStatus::Enum::FallbackOnly.Score()
	);

	assert!(
		NoticeStatus::Enum::FallbackOnly.Score()
			< NoticeStatus::Enum::Verified.Score()
	);

	let Highest = NoticeStatus::Enum::ALL
		.iter()
		.map(|Status| Status.Score())
		.max()
		.expect("non-empty lifecycle");

	assert_eq!(NoticeStatus::Enum::Verified.Score(), Highest);
}
