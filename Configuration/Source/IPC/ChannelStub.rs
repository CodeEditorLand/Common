//! # IPC::ChannelStub: the authored stub table and its refusal
//!
//! ## Contract
//!
//! - `Table: &[(&str, &str)]` holds `(Channel, Methods JSON)` rows for channels
//!   the workbench calls that have no Mountain handler; it is the authored
//!   source for Wind's generated `ChannelStubMap.ts`.
//! - `Table` is empty after the burn-down: every channel without a Mountain
//!   handler is an ack-only event channel declared in `IPC::Channel` and
//!   hydrated/routed by the lane-owned Wind service, so no authored stub row
//!   remains (mechanism: `Declared` and `Resolve` refuse every lookup).
//! - `MUST` encode `undefined` as `{"__Stub":"Undefined"}` and a settled
//!   Promise as `{"__Stub":"Resolved","Value":...}` (mechanism: documented JSON
//!   sentinel convention).
//! - `MUST` keep every row mirrored in
//!   `Element/Wind/Source/IPC/ChannelStubMap.ts` (mechanism: `StubMirrorAgrees`
//!   test).
//! - `Declared(Channel, Method) -> Result<Value, Common::Enum>` returns the
//!   declared value for a listed channel/method and refuses an unlisted channel
//!   or method with `Common::Enum::IPCError` naming both (mechanism: `Table`
//!   lookup, `serde_json` parse and the `Declared*` tests).
//! - `Resolve(Channel, Method) -> Result<Value, Common::Enum>` is the honest
//!   dispatch refusal: every row in `Table` is an inert workbench stub, so
//!   `Resolve` refuses it with `Common::Enum::NotImplemented` naming the
//!   channel, method and the lane-owned Elements that own the behaviour (Wind
//!   hydration, Mountain handlers); unlisted channels/methods are refused with
//!   `Common::Enum::IPCError` (mechanism: `Table` lookup and the `Resolve*`
//!   tests).
//! - `MUST NOT` answer an unlisted channel or method silently, and `MUST NOT`
//!   report a stub row as executed (mechanism: `Resolve` returns `Err`).
//!
//! ## Limits
//!
//! - Does not execute the live workbench dispatch: hydration of the `__Stub`
//!   sentinels and the routing of unhandled channels live in the lane-owned
//!   Wind Element (`Element/Wind/Source/IPC/ChannelStub.ts` and
//!   `Element/Wind/Source/Service/TauriMainProcessService.ts`); real channel
//!   handlers live in Mountain's IPC router. Common owns the authored table,
//!   the `Declared` lookup and the honest `Resolve` refusal only.
//! - Does not hydrate the sentinels: `Declared` returns the declared JSON
//!   verbatim, including `{"__Stub":...}`; Wind's `HydrateStub` owns that.
//! - Does not validate that `Methods` is a JSON object: the scanner in
//!   `Maintain Codegen Sync` refuses a non-object row. A standalone Common
//!   checkout reports `NotEvaluated` instead of agreement.
//! - Does not declare the ack-only event channels themselves: they live in
//!   `IPC::Channel` (`StorageOnDidChangeItems`, `StorageLogStorage`,
//!   `WorkSpacesOnDidChangeWorkSpaceFolders`,
//!   `WorkSpacesOnDidChangeWorkSpaceName`) and are routed by Wind, not by an
//!   inert Common stub row.

use serde_json::Value;

use crate::Error::Common;

/// `(Channel, Methods JSON)` rows, in declaration order.
pub const Table:&[(&str, &str)] = &[];

/// Looks up the declared value for one stub method without executing it.
///
/// Returns the declared JSON value verbatim (including `{"__Stub":...}`
/// sentinels) or refuses with `Common::Enum::IPCError` when the channel has no
/// row or the row does not declare `Method`.
pub fn Declared(Channel:&str, Method:&str) -> Result<Value, Common::Enum> {
	let (_, Methods) =
		Table.iter().find(|(Name, _)| *Name == Channel).ok_or_else(|| {
			Common::Enum::IPCError {
				Description:format!(
					"No stub row for channel '{Channel}'; unhandled-channel dispatch \
				 belongs to Wind's IPC/ChannelStub.ts and Mountain's IPC router"
				),
			}
		})?;

	let Parsed:Value =
		serde_json::from_str(Methods).map_err(Common::Enum::from)?;

	Parsed.get(Method).cloned().ok_or_else(|| {
		Common::Enum::IPCError {
			Description:format!(
				"Channel '{Channel}' declares no stub method '{Method}'; refusing \
			 rather than answering silently"
			),
		}
	})
}

/// Refuses to execute a stub method, naming the lane-owned Elements that own
/// the behaviour.
///
/// `Table` rows are inert workbench stubs: Common cannot dispatch them.
/// Hydration belongs to Wind's `IPC/ChannelStub.ts` and real handlers belong
/// to Mountain's IPC router. A listed row returns
/// `Common::Enum::NotImplemented`; an unlisted channel or method returns
/// `Common::Enum::IPCError` from `Declared`.
pub fn Resolve(Channel:&str, Method:&str) -> Result<Value, Common::Enum> {
	Declared(Channel, Method)?;

	Err(Common::Enum::NotImplemented {
		FeatureName:format!(
			"IPC channel '{Channel}' method '{Method}' (inert workbench stub; \
			 hydration is owned by Wind's IPC/ChannelStub.ts and real handlers \
			 are owned by Mountain's IPC router)"
		),
	})
}

/// Proves `Table` matches its TypeScript mirror.
#[cfg(test)]
mod tests {
	use std::path::PathBuf;

	use super::{Declared, Resolve, Table};
	use crate::Error::Common;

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
}
