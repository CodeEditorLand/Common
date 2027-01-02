//! # Transport::Manifest::Entry::Vocabulary::Plane::AsStr: the plane's declared spelling

impl super::VocabularyPlane {
	/// The plane's declared spelling, read from
	/// `Store::Foundation::Contracts::Vocabulary::Plane`.
	pub fn AsStr(&self) -> &'static str {
		use Store::Foundation::Contracts::Vocabulary::Plane as Vocabulary;

		match self {
			Self::RendererMain => Vocabulary::Renderer_Main::Const,

			Self::RendererExtHost => Vocabulary::Renderer_Ext_Host::Const,

			Self::ExtHostMain => Vocabulary::Ext_Host_Main::Const,

			Self::SharedProcess => Vocabulary::Shared_Process::Const,

			Self::SkyBridge => Vocabulary::Sky_Bridge::Const,

			Self::Tauri => Vocabulary::Tauri::Const,

			Self::Contribution => Vocabulary::Contribution::Const,

			Self::Service => Vocabulary::Service::Const,

			Self::Host => Vocabulary::Host::Const,

			Self::Artifact => Vocabulary::Artifact::Const,

			Self::Proxy => Vocabulary::Proxy::Const,

			Self::Route => Vocabulary::Route::Const,

			Self::Boundary => Vocabulary::Boundary::Const,
		}
	}
}
