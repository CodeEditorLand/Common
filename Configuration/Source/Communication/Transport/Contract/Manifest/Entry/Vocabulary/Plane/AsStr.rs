//! # Transport::Manifest::Entry::Vocabulary::Plane::AsStr: the plane's declared spelling

impl super::VocabularyPlane {

	/// The plane's declared spelling, read from
	/// `Store::Foundation::Vocabulary::Plane`.
	pub fn AsStr(&self) -> &'static str {
		use Store::Foundation::Vocabulary::Plane as Vocabulary;

		match self {
			Self::RendererMain => Vocabulary::Renderer_Main,

			Self::RendererExtHost => Vocabulary::Renderer_Ext_Host,

			Self::ExtHostMain => Vocabulary::Ext_Host_Main,

			Self::SharedProcess => Vocabulary::Shared_Process,

			Self::SkyBridge => Vocabulary::Sky_Bridge,

			Self::Tauri => Vocabulary::Tauri,

			Self::Contribution => Vocabulary::Contribution,

			Self::Service => Vocabulary::Service,

			Self::Host => Vocabulary::Host,

			Self::Artifact => Vocabulary::Artifact,

			Self::Proxy => Vocabulary::Proxy,

			Self::Route => Vocabulary::Route,

			Self::Boundary => Vocabulary::Boundary,
		}
	}
}
