//! # Surface::Identity::Build::MainThreadRPC: build a MainThreadRPC surface id

/// Builds `MainThreadRPC/<Shape>` or `MainThreadRPC/<Shape>/$<method>`.
pub fn Fn(Shape: &str, Method: Option<&str>) -> String {
	super::super::Validate::RPC::Fn("MainThreadRPC", Shape, Method)
}
