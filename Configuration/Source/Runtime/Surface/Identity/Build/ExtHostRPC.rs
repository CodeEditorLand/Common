//! # Surface::Identity::Build::ExtHostRPC: build an ExtHostRPC surface id

/// Builds `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>`.
pub fn Fn(Shape: &str, Method: Option<&str>) -> String {
	super::super::Validate::RPC::Fn("ExtHostRPC", Shape, Method)
}
