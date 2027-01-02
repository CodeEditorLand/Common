//! # Transport::Manifest::Entry::Vocabulary::Plane::ImplFromStr: FromStr parses the plane's declared spelling

impl FromStr for super::VocabularyPlane {
	type Err = anyhow::Error;

	fn from_str(Input: &str) -> Result<Self, Self::Err> {
		use Store::Foundation::Vocabulary::Plane as Vocabulary;

		match Input {
			Vocabulary::Plane::Renderer_Main::Const => Ok(Self::RendererMain),

			Vocabulary::Plane::Renderer_Ext_Host::Const => Ok(Self::RendererExtHost),

			Vocabulary::Plane::Ext_Host_Main::Const => Ok(Self::ExtHostMain),

			Vocabulary::Plane::Shared_Process::Const => Ok(Self::SharedProcess),

			Vocabulary::Plane::Sky_Bridge::Const => Ok(Self::SkyBridge),

			Vocabulary::Plane::Tauri::Const => Ok(Self::Tauri),

			Vocabulary::Plane::Contribution::Const => Ok(Self::Contribution),

			Vocabulary::Plane::Service::Const => Ok(Self::Service),

			Vocabulary::Plane::Host::Const => Ok(Self::Host),

			Vocabulary::Plane::Artifact::Const => Ok(Self::Artifact),

			Vocabulary::Plane::Proxy::Const => Ok(Self::Proxy),

			Vocabulary::Plane::Route::Const => Ok(Self::Route),

			Vocabulary::Plane::Boundary::Const => Ok(Self::Boundary),

			_ => Err(anyhow!("Unknown transport manifest plane: {}", Input)),
		}
	}
}

use std::str::FromStr;

use anyhow::anyhow;