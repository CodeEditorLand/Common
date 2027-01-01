//! # Transport::Manifest::Entry::Vocabulary::Plane::ImplFromStr: FromStr parses the plane's declared spelling

impl FromStr for super::VocabularyPlane {

	type Err = anyhow::Error;

	fn from_str(Input:&str) -> Result<Self, Self::Err> {
		use Store::Foundation::Vocabulary::Plane as Vocabulary;

		match Input {
			Vocabulary::Renderer_Main => Ok(Self::RendererMain),

			Vocabulary::Renderer_Ext_Host => Ok(Self::RendererExtHost),

			Vocabulary::Ext_Host_Main => Ok(Self::ExtHostMain),

			Vocabulary::Shared_Process => Ok(Self::SharedProcess),

			Vocabulary::Sky_Bridge => Ok(Self::SkyBridge),

			Vocabulary::Tauri => Ok(Self::Tauri),

			Vocabulary::Contribution => Ok(Self::Contribution),

			Vocabulary::Service => Ok(Self::Service),

			Vocabulary::Host => Ok(Self::Host),

			Vocabulary::Artifact => Ok(Self::Artifact),

			Vocabulary::Proxy => Ok(Self::Proxy),

			Vocabulary::Route => Ok(Self::Route),

			Vocabulary::Boundary => Ok(Self::Boundary),

			_ => Err(anyhow!("Unknown transport manifest plane: {}", Input)),
		}
	}
}

use std::str::FromStr;

use anyhow::anyhow;
