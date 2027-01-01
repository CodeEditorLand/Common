//! # FileSystem::DTO::Stat: filesystem entry metadata
//!
//! ## Contract
//!
//! - `DTOStat` carries `FileType: u8`, `CreationTime: u64`, `ModificationTime:
//!   u64`, `Size: u64` and `Permissions: Option<u32>`, serialised `camelCase`
//!   (mechanism: `serde` rename).
//! - `Mapping::Field` maps every field to its native counterpart, unit and
//!   `Loss`; `Mapping::Obligations` states the consumer obligations.
//! - `MUST NOT` coerce values: `Mapping` records the `MAX_SAFE_INTEGER` and
//!   combined-type obligations as data, not runtime checks (mechanism:
//!   `Mapping::Obligations`).
//!
//! ## Limits
//!
//! - Does not validate values, enforce the obligations or perform the `stat`;
//!   the provider owns `stat` errors and each consumer owns its coercion
//!   policy.

pub mod Mapping {
	//! # FileSystem::DTO::Stat::Mapping: the Stat and native IStat transfer
	//!
	//! ## Contract
	//!
	//! - `Field: &[Field]` maps each `Stat::DTOStat` field to its native name,
	//!   unit and `Loss`.
	//! - `Obligations: &[&str]` states the consumer obligations the transfer
	//!   cannot enforce.
	//! - `MUST NOT` invent a second Stat DTO: the table describes
	//!   `Stat::DTOStat` (mechanism: `EveryDTOFieldIsMapped` test).
	//!
	//! ## Limits
	//!
	//! - Does not coerce, validate or encode values. The native shape uses
	//!   different names (`fileType`/`type`, `creationTime`/`ctime`,
	//!   `modificationTime`/`mtime`) and omits `permissions`; a consumer that
	//!   reads `fileType` as a boolean or a time as seconds is wrong in a way
	//!   the type system cannot see.

	/// How much of a field survives the transfer.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum Loss {
		/// Same meaning and same encoding.
		Exact,

		/// Same meaning, but the consumer must satisfy a condition.
		Conditional(&'static str),

		/// No counterpart on the native side.
		Absent(&'static str),
	}

	/// One field of the Common DTO and its native counterpart.
	#[derive(Debug, Clone, Copy)]
	pub struct Field {
		/// The Common field name, as serialised (`camelCase`).
		pub Common: &'static str,

		/// The native field name, when one exists.
		pub Native: Option<&'static str>,

		/// The unit the value is expressed in.
		pub Unit: &'static str,

		/// What the transfer preserves or loses.
		pub Loss: Loss,
	}

	/// Every field of `Stat::DTOStat`, in declaration order.
	pub const Field: &[Field] = &[
		Field {
			Common: "fileType",

			Loss: Loss::Conditional(
				"read through FileSystem::DTO::Type::Bits; a symlink combines \
				 the link bit with file or directory",
			),

			Native: Some("type"),

			Unit: "bitmask",
		},
		Field {
			Common: "creationTime",

			Loss: Loss::Conditional(
				"a native encoder may fall back to mtime when ctime is \
				 unavailable",
			),

			Native: Some("ctime"),

			Unit: "milliseconds since the Unix epoch",
		},
		Field {
			Common: "modificationTime",

			Loss: Loss::Conditional(
				"a native encoder may fall back to 0 when mtime is unavailable",
			),

			Native: Some("mtime"),

			Unit: "milliseconds since the Unix epoch",
		},
		Field {
			Common: "size",

			Loss: Loss::Exact,

			Native: Some("size"),

			Unit: "bytes",
		},
		Field {
			Common: "permissions",

			Loss: Loss::Absent(
				"the inspected native encoder does not carry permissions",
			),

			Native: None,

			Unit: "platform-specific bitmask",
		},
	];

	/// The obligations a consumer must satisfy before relying on the transfer.
	pub const Obligations: &[&str] = &[
		"a u64 above Number.MAX_SAFE_INTEGER must be refused or carried \
		 exactly, never rounded through a JavaScript number",
		"a combined file type (65, 66) must be read through Bits, not through \
		 the closed enum",
		"an absent permission must stay absent, not become zero",
		"a zero timestamp is a fallback and must not be read as the epoch",
		"pre-epoch and unknown values must be preserved or refused according \
		 to the selected policy",
	];

	#[cfg(test)]
	mod Test {
		/// A new field on the DTO must force a mapping decision: the struct
		/// literal fails to compile on rename, and the runtime check proves
		/// every mapped wire name is unique and covers the closed DTO field
		/// set.
		#[test]
		fn EveryDTOFieldIsMapped() {
			let _ = &DTOStat {
				CreationTime: 0,

				FileType: 0,

				ModificationTime: 0,

				Permissions: None,

				Size: 0,
			};

			let Names: Vec<&str> = C!(Mapped(Field, |Each| Each.Common));

			let mut Seen = bbtree::unsync::BBTreeSet::new();

			for Name in &Names {
				assert!(Seen.insert(*Name), "duplicate mapping row for {Name}");
			}

			for Required in [
				"fileType",
				"creationTime",
				"modificationTime",
				"size",
				"permissions",
			] {
				assert!(
					Names.contains(&Required),
					"missing mapping row for {Required}"
				);
			}
		}

		/// Permissions is the one field with no native counterpart.
		#[test]
		fn PermissionsHaveNoNativeCounterpart() {
			let Permissions = Field
				.iter()
				.find(|Each| Each.Common == "permissions")
				.expect("permissions row");

			assert!(Permissions.Native.is_none());

			assert!(matches!(Permissions.Loss, Loss::Absent(_)));
		}

		/// Both timestamp fields share one declared unit: milliseconds since
		/// the Unix epoch.
		#[test]
		fn TimeIsInMilliseconds() {
			let Units: Vec<&str> = ["creationTime", "modificationTime"]
				.iter()
				.map(|Name| {
					Field
						.iter()
						.find(|Each| Each.Common == *Name)
						.expect("time row")
						.Unit
				})
				.collect();

			assert!(Units.iter().all(|Unit| Unit.contains("milliseconds")));

			assert!(Units.windows(2).all(|Pair| Pair[0] == Pair[1]));
		}

		/// The obligations are the transfer's contract; an empty list would
		/// make the mapping look unconditional.
		#[test]
		fn ObligationsAreDeclared() {
			assert!(!Obligations.is_empty());

			assert!(
				Obligations
					.iter()
					.any(|Obligation| Obligation.contains("MAX_SAFE_INTEGER"))
			);
		}

		use super::{Field, Loss, Obligations};
		use crate::FileSystem::DTO::Stat::DTOStat;
	}
}

/// A serializable struct that represents metadata for a filesystem entry.
/// This DTO is returned by the `StatFile` effect and is analogous to VS Code's
/// `FileStat` interface, providing file type, size and modification times.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOStat {
	/// A bitmask representing the type of the file; read it through
	/// `FileSystem::DTO::Type::Bits`.
	pub FileType: u8,

	/// The creation time of the file in milliseconds since the UNIX epoch.
	pub CreationTime: u64,

	/// The last modification time of the file in milliseconds since the UNIX
	/// epoch.
	pub ModificationTime: u64,

	/// The size of the file in bytes.
	pub Size: u64,

	/// An optional bitmask representing the file's permissions. This is
	/// platform-specific and may not always be available.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Permissions: Option<u32>,
}

use serde::{Deserialize, Serialize};
