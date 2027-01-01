//! # Surface::Identity::Build::Node: build a Node surface id

/// Builds `Node/<builtin>`.
pub fn Fn(Builtin: &str) -> String { format!("Node/{Builtin}") }
