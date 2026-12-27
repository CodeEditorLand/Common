//! # IPC::Wire: the shared generator for a variant-to-wire enum
//!
//! ## Contract
//!
//! - `DefineWireEnum!` expands a `Variant => "wire"` table into a `pub enum
//!   Enum` with `Name`, `AsStr`, `All`, `Display` and (with `From =
//!   Some("<error>: {}")`) `FromStr` implementations. `Name`, `AsStr` and `All`
//!   are `const fn`, so a `static` table built from these enums can assert
//!   wire/lane consistency in a `const` context.
//! - `MUST` derive `Clone, Copy, Debug, Eq, Hash, PartialEq` on the generated
//!   enum (mechanism: the macro's derive list).
//! - `MUST` keep the wire string in the table, never derived from the Rust
//!   spelling (mechanism: the `AsStr` match).
//! - Refuses an unknown wire string with the caller's error message naming the
//!   wire (mechanism: `FromStr` `match` arm).
//!
//! ## Limits
//!
//! - Does not check wire uniqueness at compile time; each table's test guards
//!   it.
//! - The generated `Name` uses `stringify!`, so a variant cannot carry a
//!   different wire spelling unless the table says so.
//!
//! Because: `IPC::Channel`, `IPC::SkyEvent` and `IPC::DTO::Target` carried the
//! same generator three times; one macro keeps their expansions in step.

/// Expands a `Variant => "wire"` table into `Enum` and its wire impls.
#[macro_export]
macro_rules! DefineWireEnum {

	(
		Doc = $Doc:literal,

		From = None,

		$( $Variant:ident => $Wire:literal, )*
	) => {
		$crate::DefineWireEnum!(@base $Doc; $( $Variant => $Wire, )*);
	};

	(
		Doc = $Doc:literal,

		From = Some($Error:literal),

		$( $Variant:ident => $Wire:literal, )*
	) => {
		$crate::DefineWireEnum!(@base $Doc; $( $Variant => $Wire, )*);

		$crate::DefineWireEnum!(@parse $Error; $( $Variant => $Wire, )*);
	};

	(@base $Doc:literal; $( $Variant:ident => $Wire:literal, )*) => {
		#[doc = $Doc]
		#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
		pub enum Enum {
			$($Variant,)*
		}

		impl Enum {
			/// The variant's own identifier.
			///
			/// A caller that needs the name (a log line, a diagnostic, a
			/// generated table) reads this instead of `Debug` formatting, so
			/// the spelling cannot be changed by a derive attribute.
			pub const fn Name(&self) -> &'static str {
				match self {
					$(Self::$Variant => stringify!($Variant),)*
				}
			}

			/// Wire string produced on the transport.
			pub const fn AsStr(&self) -> &'static str {
				match self {
					$(Self::$Variant => $Wire,)*
				}
			}

			/// Full set of variants, in declaration order.
			pub const fn All() -> &'static [Self] {
				&[$(Self::$Variant,)*]
			}
		}

		impl ::std::fmt::Display for Enum {
			fn fmt(&self, Formatter:&mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
				Formatter.write_str(self.AsStr())
			}
		}
	};

	(@parse $Error:literal; $( $Variant:ident => $Wire:literal, )*) => {
		impl ::std::str::FromStr for Enum {
			type Err = ::std::string::String;

			fn from_str(Wire:&str) -> ::std::result::Result<Self, Self::Err> {
				match Wire {
					$($Wire => Ok(Self::$Variant),)*
					_ => Err(format!($Error, Wire)),
				}
			}
		}
	};
}
