//! # Surface::Identity::Build::VSCode: build a VSCode surface id

/// Builds `VSCode/<module-path>/<Symbol>/<member>`.
pub fn Fn(Module_Path: &str, Symbol: &str, Member: &str) -> String {
	format!("VSCode/{Module_Path}/{Symbol}/{Member}")
}
