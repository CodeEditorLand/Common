//! # Transport::Manifest::Entry::Vocabulary::Plane::AsStr: the plane's declared spelling

impl super::VocabularyPlane {
	/// The plane's declared spelling, read from
	/// `Store::Foundation::Vocabulary::Plane`.
	pub fn AsStr(&self) -> &'static str {
		use Store::Foundation::Vocabulary::Plane as Vocabulary;

		match self {
			Self::RendererMain => Vocabulary::Plane::Renderer_Main::Const,

			Self::RendererExtHost => Vocabulary::Plane::Renderer_Ext_Host::Const,

			Self::ExtHostMain => Vocabulary::Plane::Ext_Host_Main::Const,

			Self::SharedProcess => Vocabulary::Plane::Shared_Process::Const,

			Self::SkyBridge => Vocabulary::Plane::Sky_Bridge::Const,

			Self::Tauri => Vocabulary::Plane::Tauri::Const,

			Self::Contribution => Vocabulary::Plane::Contribution::Const,

			Self::Service => Vocabulary::Plane::Service::Const,

			Self::Host => Vocabulary::Plane::Host::Const,

			Self::Artifact => Vocabulary::Plane::Artifact::Const,

			Self::Proxy => Vocabulary::Plane::Proxy::Const,

			Self::Route => Vocabulary::Plane::Route::Const,

			Self::Boundary => Vocabulary::Plane::Boundary::Const,
		}
	}
}