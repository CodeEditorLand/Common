//! # Transport::Manifest::Entry::Vocabulary::Plane::ImplFromStr: FromStr parses the plane's declared spelling

impl FromStr for super::VocabularyPlane {
	type Err = anyhow::Error;

	fn from_str(Input: &str) -> Result<Self, Self::Err> {
		use Store::Foundation::Contracts::Vocabulary::Plane as Vocabulary;

		match Input {
			Vocabulary::Renderer_Main::Const => Ok(Self::RendererMain),

			Vocabulary::Renderer_Ext_Host::Const => Ok(Self::RendererExtHost),

			Vocabulary::Ext_Host_Main::Const => Ok(Self::ExtHostMain),

			Vocabulary::Shared_Process::Const => Ok(Self::SharedProcess),

			Vocabulary::Sky_Bridge::Const => Ok(Self::SkyBridge),

			Vocabulary::Tauri::Const => Ok(Self::Tauri),

			Vocabulary::Contribution::Const => Ok(Self::Contribution),

			Vocabulary::Service::Const => Ok(Self::Service),

			Vocabulary::Host::Const => Ok(Self::Host),

			Vocabulary::Artifact::Const => Ok(Self::Artifact),

			Vocabulary::Proxy::Const => Ok(Self::Proxy),

			Vocabulary::Route::Const => Ok(Self::Route),

			Vocabulary::Boundary::Const => Ok(Self::Boundary),

			_ => Err(anyhow!("Unknown transport manifest plane: {}", Input)),
		}
	}
}

use std::str::FromStr;

use anyhow::anyhow;
