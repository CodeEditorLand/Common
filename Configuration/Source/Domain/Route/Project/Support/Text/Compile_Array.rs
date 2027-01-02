//! # Project::Support::Text::Compile_Array: Renders one TypeScript `Compile` string-literal array.

/// Renders one TypeScript `Compile` string-literal array.
pub(in crate::Domain::Route::Project) fn Fn(Compile: &[&str]) -> String {
	let Values: Vec<String> = Compile
		.iter()
		.map(|Each| format!("\"{}\"", Quote::Fn(Each)))
		.collect();

	format!("[{}]", Values.join(", "))
}

use super::{Quote};
