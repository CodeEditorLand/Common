//! # Surface::State: Verified Contract Unit lifecycle, implementation and verification state

/// Where a typed surface member is in the contract lifecycle.
///
/// Compatibility path: the one canonical lifecycle/status owner is
/// `crate::Notice::NoticeStatus::Enum` (Declared -> Described -> Owned ->
/// Implemented -> Reachable -> Verified, plus the terminal implementation
/// statuses Disabled/Missing/Stub/FallbackOnly). `Lifecycle::Enum` re-exports
/// that canonical enum; `Score()` and the serde derives live on it in
/// `Common::Notice`.
pub mod Lifecycle {
	/// Canonical notice status enum (`crate::Notice::NoticeStatus::Enum`).
	pub use crate::Notice::NoticeStatus::Enum;
}

/// How a typed surface member is implemented.
Carrier::Define_Closed_Module!(Implementation, Native, Bridge, Stock, FallbackOnly, Disabled, Stub, Missing);

impl Implementation::Enum {
	/// Whether the implementation is explicitly disabled.
			pub const fn Is_Disabled(self) -> bool { matches!(self, Enum::Disabled) }

			/// Whether the implementation is a stub or missing.
			pub const fn Is_Missing_Or_Stub(self) -> bool {
				matches!(self, Enum::Stub | Enum::Missing)
			}

			/// Portable implementation score (0..=100); Disabled scores 0 and is reported separately.
			pub const fn Score(self) -> u8 {
				match self {
					Enum::Native | Enum::Bridge | Enum::Stock => 100,
					Enum::FallbackOnly => 60,
					Enum::Disabled => 0,
					Enum::Stub => 25,
					Enum::Missing => 0,
				}
			}
}


/// How far a typed surface member has been verified.
Carrier::Define_Closed_Module!(Verification, None, Static, Conformance, Packaged, Runtime, RealExtension);

impl Verification::Enum {
	/// Portable verification score (0..=100).
			pub const fn Score(self) -> u8 {
				match self {
					Enum::None => 0,
					Enum::Static => 20,
					Enum::Conformance => 40,
					Enum::Packaged => 60,
					Enum::Runtime => 80,
					Enum::RealExtension => 100,
				}
			}
}
