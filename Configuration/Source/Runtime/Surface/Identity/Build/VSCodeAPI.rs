//! # Surface::Identity::Build::VSCodeAPI: build a VSCodeAPI surface id

/// Builds `VSCodeAPI/<namespace>/<member>`.
pub fn Fn(Namespace: &str, Member: &str) -> String {
	format!("VSCodeAPI/{Namespace}/{Member}")
}
