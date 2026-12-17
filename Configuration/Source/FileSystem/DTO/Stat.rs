//! # FileSystemStatDTO
//!
//! ## What this is
//!
//! The serializable metadata for a filesystem entry (analogous to VS Code's
//! `FileStat`): type bitmask, creation/modification times in milliseconds,
//! size in bytes and optional permissions, plus the `Mapping` child for the
//! native `IStat` transfer.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the provider owns
//!   stat errors.

use serde::{Deserialize, Serialize};

pub mod Mapping {

	//! # FileSystem::DTO::Stat::Mapping: what crosses, and what is lost
	//!
	//! ## What this is
	//!
	//! The declared transfer between `Stat::Struct` (the Common DTO) and the
	//! native `IStat` shape Mountain encodes and Wind decodes. It records field
	//! correspondence, units and loss as data, so the mismatch is stated once
	//! instead of being rediscovered at each consumer.
	//!
	//! ## Why it exists
	//!
	//! The two shapes disagree in every name and in one meaning:
	//!
	//! | Common | Native | Note |
	//! | --- | --- | --- |
	//! | `fileType` | `type` | a bitmask, not a closed kind |
	//! | `creationTime` | `ctime` | milliseconds since the Unix epoch |
	//! | `modificationTime` | `mtime` | milliseconds since the Unix epoch |
	//! | `size` | `size` | bytes |
	//! | `permissions` | absent | optional here, not carried natively |
	//!
	//! A consumer that reads `fileType` as a boolean, or `creationTime` as
	//! seconds, is wrong in a way that type checking cannot see.
	//!
	//! ## What it refuses
	//!
	//! - A silent coercion: a `u64` above `Number.MAX_SAFE_INTEGER` must be
	//!   refused or carried exactly, never rounded.
	//! - An invented field: this module declares a mapping; it does not create
	//!   a second Stat DTO.
	//!
	//! Exports: `Fields`, `Obligations`.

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
		pub Common:&'static str,

		/// The native field name, when one exists.
		pub Native:Option<&'static str>,

		/// The unit the value is expressed in.
		pub Unit:&'static str,

		/// What the transfer preserves or loses.
		pub Loss:Loss,
	}

	/// Every field of `Stat::Struct`, in declaration order.
	pub const Fields:&[Field] = &[
		Field {
			Common:"fileType",

			Native:Some("type"),

			Unit:"bitmask",

			Loss:Loss::Conditional(
				"read through FileSystem::DTO::Type::Bits; a symlink combines \
				 the link bit with file or directory",
			),
		},
		Field {
			Common:"creationTime",

			Native:Some("ctime"),

			Unit:"milliseconds since the Unix epoch",

			Loss:Loss::Conditional(
				"a native encoder may fall back to mtime when ctime is \
				 unavailable",
			),
		},
		Field {
			Common:"modificationTime",

			Native:Some("mtime"),

			Unit:"milliseconds since the Unix epoch",

			Loss:Loss::Conditional(
				"a native encoder may fall back to 0 when mtime is unavailable",
			),
		},
		Field {
			Common:"size",

			Native:Some("size"),

			Unit:"bytes",

			Loss:Loss::Exact,
		},
		Field {
			Common:"permissions",

			Native:None,

			Unit:"platform-specific bitmask",

			Loss:Loss::Absent(
				"the inspected native encoder does not carry permissions",
			),
		},
	];

	/// The obligations a consumer must satisfy before relying on the transfer.
	pub const Obligations:&[&str] = &[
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

		use super::{Fields, Loss, Obligations};
		use crate::FileSystem::DTO::Stat::Struct;

		/// A new field on the DTO must force a mapping decision.
		#[test]
		fn EveryDtoFieldIsMapped() {
			// The struct is the source of the field count; this test fails to
			// compile if a field is renamed and fails at run time if one is
			// added without a mapping row.
			let _ = &Struct {
				FileType:0,

				CreationTime:0,

				ModificationTime:0,

				Size:0,

				Permissions:None,
			};

			let Names:Vec<&str> = C!(Mapped(Fields, |Field| Field.Common));

			assert_eq!(
				Names,
				vec![
					"fileType",
					"creationTime",
					"modificationTime",
					"size",
					"permissions"
				]
			);
		}

		#[test]
		fn PermissionsHaveNoNativeCounterpart() {
			let Permissions = Fields
				.iter()
				.find(|Field| Field.Common == "permissions")
				.expect("permissions row");

			assert!(Permissions.Native.is_none());

			assert!(matches!(Permissions.Loss, Loss::Absent(_)));
		}

		#[test]
		fn TimeIsInMilliseconds() {
			for Name in ["creationTime", "modificationTime"] {
				let Field = Fields
					.iter()
					.find(|Field| Field.Common == Name)
					.expect("time row");

				assert_eq!(Field.Unit, "milliseconds since the Unix epoch");
			}
		}

		/// The obligations are the transfer's contract; an empty list would
		/// make the mapping look unconditional.
		#[test]
		fn ObligationsAreDeclared() {
			assert!(Obligations.len() >= 4);

			assert!(
				Obligations
					.iter()
					.any(|Obligation| Obligation.contains("MAX_SAFE_INTEGER"))
			);
		}
	}
}

/// A serializable struct that represents metadata for a filesystem entry.
/// This DTO is returned by the `StatFile` effect and is analogous to VS Code's
/// `FileStat` interface, providing essential information like file type, size,

/// and modification times.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// A bitmask representing the type of the file.
	/// @see FileTypeDTO
	pub FileType:u8,

	/// The creation time of the file in milliseconds since the UNIX epoch.
	pub CreationTime:u64,

	/// The last modification time of the file in milliseconds since the UNIX
	/// epoch.
	pub ModificationTime:u64,

	/// The size of the file in bytes.
	pub Size:u64,

	/// An optional bitmask representing the file's permissions. This is
	/// platform-specific and may not always be available.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Permissions:Option<u32>,
}
