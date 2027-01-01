//! # Surface::Kind: the closed taxonomy of typed VS Code surfaces

// The closed taxonomy of typed VS Code surfaces.
Carrier::Define_Closed_Enum!(
	Enum,
	Default = ExtensionAPI,
	ExtensionAPI,
	MainThreadProtocol,
	HostBoundaryIPC,
	WorkbenchService,
	Contribution,
	Provider,
	ObjectHandle,
	State,
	Effect,
	UserInterfaceLocalOnly,
	BuildDerivation,
	ExternalProtocol
);

impl Enum {
	/// Whether the kind crosses a process/transport boundary.
	pub const fn Is_Communication(self) -> bool {
		matches!(
			self,
			Enum::ExtensionAPI
				| Enum::MainThreadProtocol
				| Enum::HostBoundaryIPC
				| Enum::Provider
				| Enum::ExternalProtocol
				| Enum::Effect
		)
	}

	/// Whether the kind is a stock TypeScript local-only surface with no
	/// transport.
	pub const fn Is_Local_Only(self) -> bool {
		matches!(self, Enum::UserInterfaceLocalOnly)
	}
}
