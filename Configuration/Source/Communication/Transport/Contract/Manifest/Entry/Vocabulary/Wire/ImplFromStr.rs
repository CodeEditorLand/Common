//! # Transport::Manifest::Entry::Vocabulary::Wire::ImplFromStr: FromStr parses the wire's declared spelling

impl FromStr for super::Enum {
	type Err = anyhow::Error;

	fn from_str(Input:&str) -> Result<Self, Self::Err> {
		match Input {
			"GrpcNative" => Ok(Self::GrpcNative),

			"GrpcWeb" => Ok(Self::GrpcWeb),

			"TauriIPC" => Ok(Self::TauriIPC),

			"TauriChannel" => Ok(Self::TauriChannel),

			"TauriEvents" => Ok(Self::TauriEvents),

			"WebSocket" => Ok(Self::WebSocket),

			"ElectronIPC" => Ok(Self::ElectronIPC),

			"None" => Ok(Self::None),

			_ => Err(anyhow!("Unknown transport wire: {}", Input)),
		}
	}
}

use std::str::FromStr;

use anyhow::anyhow;
