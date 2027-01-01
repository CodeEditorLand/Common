//! # Transport::Type::stdstrFromStr: Enum implementation

impl std::str::FromStr for TransportMessageEnum {

	type Err = anyhow::Error;

	fn from_str(Input:&str) -> Result<Self, Self::Err> {
		match Input.to_lowercase().as_str() {
			"grpc" => Ok(Self::gRPC),

			"ipc" => Ok(Self::IPC),

			"wasm" => Ok(Self::WASM),

			"unknown" => Ok(Self::Unknown),

			_ => Err(anyhow::anyhow!("Unknown transport type: {}", Input)),
		}
	}
}

use std::fmt;

use serde::{Deserialize, Serialize};

use super::TransportMessageEnum;
