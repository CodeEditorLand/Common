//! # Surface::State: Verified Contract Unit lifecycle, implementation and verification state

/// Where a typed surface member is in the contract lifecycle.
pub mod Lifecycle {
	/// Contract lifecycle state, ordered Declared -> Described -> Owned ->
	/// Implemented -> Reachable -> Verified.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
	pub enum Enum {
		/// The member exists in the upstream VS Code fact set.
		Declared,

		/// A descriptor row describes the member (type signature, pattern, owner).
		Described,

		/// An owner is assigned (StockRenderer, Mountain, Node, External, Maintain, Rest).
		Owned,

		/// An implementation exists (native, bridge, stock, fallback, stub or disabled).
		Implemented,

		/// The implementation is reachable from the runtime path (no dead-end/fallback-only).
		Reachable,

		/// Verification (static, conformance, packaged, runtime or real extension) passed.
		Verified,
	}

	impl Enum {
		/// Every state in lifecycle order.
		pub const ALL:&[Enum] = &[
			Enum::Declared,
			Enum::Described,
			Enum::Owned,
			Enum::Implemented,
			Enum::Reachable,
			Enum::Verified,
		];

		/// Canonical state label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Declared => "Declared",
				Enum::Described => "Described",
				Enum::Owned => "Owned",
				Enum::Implemented => "Implemented",
				Enum::Reachable => "Reachable",
				Enum::Verified => "Verified",
			}
		}

		/// Parses the canonical state label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}

		/// Portable lifecycle score (0..=100).
		pub const fn Score(self) -> u8 {
			match self {
				Enum::Declared => 10,
				Enum::Described => 20,
				Enum::Owned => 35,
				Enum::Implemented => 55,
				Enum::Reachable => 75,
				Enum::Verified => 100,
			}
		}
	}
}

/// How a typed surface member is implemented.
pub mod Implementation {
	/// Implementation kind; `Disabled` is reported separately from `Missing`/`Stub`.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
	pub enum Enum {
		/// Implemented natively in Rust at the owning Element.
		Native,

		/// Implemented through the generic `Bridge<P>` factory.
		Bridge,

		/// Owned by stock VS Code TypeScript (renderer/extension host/workbench).
		Stock,

		/// Fallback-only path reachable only when the primary owner is absent.
		FallbackOnly,

		/// Explicitly disabled by policy; never counted as Missing or Stub.
		Disabled,

		/// Stub or no-op placeholder.
		Stub,

		/// No implementation exists.
		Missing,
	}

	impl Enum {
		/// Every implementation kind.
		pub const ALL:&[Enum] = &[
			Enum::Native,
			Enum::Bridge,
			Enum::Stock,
			Enum::FallbackOnly,
			Enum::Disabled,
			Enum::Stub,
			Enum::Missing,
		];

		/// Canonical implementation label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Native => "Native",
				Enum::Bridge => "Bridge",
				Enum::Stock => "Stock",
				Enum::FallbackOnly => "FallbackOnly",
				Enum::Disabled => "Disabled",
				Enum::Stub => "Stub",
				Enum::Missing => "Missing",
			}
		}

		/// Parses the canonical implementation label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}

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
}

/// How far a typed surface member has been verified.
pub mod Verification {
	/// Verification level; `None` means no verification evidence yet.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
	pub enum Enum {
		/// No verification evidence.
		None,

		/// Static reading/validation only.
		Static,

		/// Conformance suite passed.
		Conformance,

		/// Packaged app probe passed.
		Packaged,

		/// Runtime probe passed.
		Runtime,

		/// Real upstream extension suite passed.
		RealExtension,
	}

	impl Enum {
		/// Every verification level.
		pub const ALL:&[Enum] = &[
			Enum::None,
			Enum::Static,
			Enum::Conformance,
			Enum::Packaged,
			Enum::Runtime,
			Enum::RealExtension,
		];

		/// Canonical verification label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::None => "None",
				Enum::Static => "Static",
				Enum::Conformance => "Conformance",
				Enum::Packaged => "Packaged",
				Enum::Runtime => "Runtime",
				Enum::RealExtension => "RealExtension",
			}
		}

		/// Parses the canonical verification label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}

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
}
