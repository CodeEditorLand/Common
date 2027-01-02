//! # Project::Support::Text::Axes_Literal: Renders the optional `Axes` object literal body; `None` when every axis is

/// Renders the optional `Axes` object literal body; `None` when every axis is
/// at its default.
pub(in crate::Domain::Route::Project) fn Fn(Axes: Routes::Axes::Struct) -> Option<String> {
	if Axes.Is_None() {
		return None;
	}

	let mut Parts: Vec<String> = Vec::new();

	if !Axes.Hosts.is_empty() {
		Parts.push(format!("Hosts: \"{}\"", Quote::Fn(Axes.Hosts)));
	}

	if !Axes.Windows.is_empty() {
		Parts.push(format!("Windows: \"{}\"", Quote::Fn(Axes.Windows)));
	}

	if !Axes.Workspace.is_empty() {
		Parts.push(format!("Workspace: \"{}\"", Quote::Fn(Axes.Workspace)));
	}

	if Axes.Offline {
		Parts.push(String::from("Offline: true"));
	}

	Some(Parts.join(", "))
}

use crate::Domain::Route::Routes;
use super::{Quote};
