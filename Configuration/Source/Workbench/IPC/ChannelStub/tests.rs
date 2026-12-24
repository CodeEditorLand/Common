//! # IPC::ChannelStub::tests: stub table refusal tests

use super::Table::Const as Table;
use super::Declared::Fn as Declared;
use super::Resolve::Fn as Resolve;
use crate::Error::Common;
use std::path::PathBuf;

	/// The stub table is empty after the burn-down: every channel is served by
	/// a Mountain handler, so `Declared` refuses any lookup by channel name.
	#[test]
	fn DeclaredRefusesWhenTableEmpty() {
		match Declared("policy", "serialize") {
			Err(Common::Enum::IPCError { Description }) => {
				assert!(Description.contains("policy"), "{Description}");
			},

			Other => panic!("expected IPCError refusal, got {Other:?}"),
		}
	}

	/// A second lookup also refuses, naming the requested channel, never
	/// answering silently.
	#[test]
	fn DeclaredRefusesUnknownMethodWhenTableEmpty() {
		match Declared("userDataSync", "hasLocalData") {
			Err(Common::Enum::IPCError { Description }) => {
				assert!(Description.contains("userDataSync"), "{Description}");
			},

			Other => panic!("expected IPCError refusal, got {Other:?}"),
		}
	}

	/// `Resolve` on an empty table refuses through `Declared` instead of
	/// pretending a stub ran.
	#[test]
	fn ResolveRefusesWhenTableEmpty() {
		match Resolve("policy", "serialize") {
			Err(Common::Enum::IPCError { Description }) => {
				assert!(Description.contains("policy"), "{Description}");
			},

			Other => panic!("expected IPCError refusal, got {Other:?}"),
		}
	}

	/// An unlisted channel is refused by name, never answered silently.
	#[test]
	fn ResolveRefusesUnknownChannel() {
		match Resolve("noSuchChannel", "noSuchMethod") {
			Err(Common::Enum::IPCError { Description }) => {
				assert!(Description.contains("noSuchChannel"), "{Description}");
			},

			Other => panic!("expected IPCError refusal, got {Other:?}"),
		}
	}

	/// An unknown method is refused naming the channel, never answered
	/// silently.
	#[test]
	fn ResolveRefusesUnknownMethod() {
		match Resolve("userDataSync", "noSuchMethod") {
			Err(Common::Enum::IPCError { Description }) => {
				assert!(Description.contains("userDataSync"), "{Description}");
			},

			Other => panic!("expected IPCError refusal, got {Other:?}"),
		}
	}

	/// Guards against drift between `Table` and its TS mirror at
	/// `Element/Wind/Source/IPC/ChannelStubMap.ts`. A standalone Common
	/// checkout has no Wind sibling: that is `NotEvaluated`, never agreement.
	#[test]
	fn StubMirrorAgrees() {
		let At = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/IPC/ChannelStubMap.ts");

		let Text = match std::fs::read_to_string(&At) {
			Ok(Each) => Each,

			Err(_) => {
				println!("NotEvaluated: {} missing", At.display());

				return;
			},
		};

		for (Channel, Methods) in Table {
			assert!(
				Text.contains(&format!(
					"	{{ Channel: \"{Channel}\", Methods: {Methods} }},\n"
				)),
				"stub row {Channel} missing from ChannelStubMap.ts"
			);
		}

		assert_eq!(
			Text.lines()
				.filter(|Line| Line.starts_with("	{ Channel: "))
				.count(),
			Table.len()
		);
	}
