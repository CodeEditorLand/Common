//! # IPC::Descriptor::Macro: the one descriptor table macro
//!
//! ## Contract
//!
//! - `DefineIpcDescriptors! { Row, ... }` emits `pub static ROWS:
//!   &[$crate::IPC::Descriptor::Row::Struct]` in the invoking module from the
//!   one authored row list.
//!
//! ## Limits
//!
//! - Table construction only; validation and views live in `Validate` and
//!   `Table`.

macro_rules! DefineIpcDescriptors {
	($($Row:expr),* $(,)?) => {
		pub static ROWS: &[$crate::IPC::Descriptor::Row::Struct] = &[$($Row),*];
	};
}

pub(crate) use DefineIpcDescriptors;
