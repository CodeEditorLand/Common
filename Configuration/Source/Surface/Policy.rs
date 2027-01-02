//! # Surface::Policy: the typed surface reply and classification policy rows
//!
//! ## Contract
//!
//! - `NoSinkRow`: one typed route/preset reply policy row for a build route
//!   with no renderer relay sink attached; its `ReplyPolicy` is
//!   `Mapping::ReplyPolicy::Enum::RefuseNoRenderer`.
//! - `Has_Renderer_Sink(Shell, Workbench, ExtensionHost, Transport)`: the one
//!   predicate over the closed `Common::Domain::Route::Dimension` values. A
//!   renderer relay sink exists only when a renderer shell (`Tauri`,
//!   `Electron`) hosts a renderer workbench (`Static`, `Bundled`, `Sky`,
//!   `Embedded`, `Desktop`) with a Node-side extension host (`CocoonNode`,
//!   `CocoonInProcess`, `None`) over a renderer transport (`TauriIPC`,
//!   `TauriChannel`, `TauriEvents`, `VinegRPC`, `VinegRPCWeb`, `ElectronIPC`).
//! - `NoSink_Routes()` derives one row per numbered route, `R24` variant, route
//!   preset, route alias and extra preset whose shape has no renderer sink,
//!   from `Common::Domain::Route::Routes`; no hand route list exists.
//! - `NodeBuiltinRow` / `NodeBuiltins`: the typed Node runtime builtin module
//!   surfaces (`Node/<module>`) the workbench renderer may call through Node
//!   builtins.
//! - `MUST NOT` duplicate `Common::Domain::Route::Routes`: every route name and
//!   dimension is read from that owner.
//!
//! ## Limits
//!
//! - Policy data and the route-sink predicate only; descriptor projection lives
//!   in `DeriveTransport` and runtime refusal stays with the owning Elements.

/// Renderer shells that host a renderer relay sink.
pub const Renderer_Shells: &[&str] = &["Electron", "Tauri"];

/// Workbench dimensions that host a renderer relay sink.
pub const Renderer_Workbenches: &[&str] =
	&["Bundled", "Desktop", "Embedded", "Sky", "Static"];

/// Extension-host dimensions that keep a Node-side ext-host relay sink.
pub const Renderer_Extension_Hosts: &[&str] =
	&["CocoonInProcess", "CocoonNode", "None"];

/// Transport dimensions that carry a renderer relay sink.
pub const Renderer_Transports: &[&str] = &[
	"ElectronIPC",
	"TauriChannel",
	"TauriEvents",
	"TauriIPC",
	"VinegRPC",
	"VinegRPCWeb",
];

/// The typed reason of a route with no renderer relay sink.
pub const Reason_No_Renderer_Sink: &str = "NoRendererRelaySink";

/// One typed route/preset reply policy row for a route with no renderer sink.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoSinkRow {
	/// Route, `R24` variant, preset or alias name from
	/// `Common::Domain::Route`.
	pub Route: &'static str,

	/// Shell dimension of the route.
	pub Shell: &'static str,

	/// Workbench dimension of the route.
	pub Workbench: &'static str,

	/// Extension-host dimension of the route.
	pub ExtensionHost: &'static str,

	/// Transport dimension of the route.
	pub Transport: &'static str,

	/// Reply policy of the route's renderer-reply surfaces.
	pub ReplyPolicy: super::Mapping::ReplyPolicy::Enum,

	/// Typed no-renderer-sink reason.
	pub Reason: &'static str,
}

/// Whether a route shape hosts a renderer relay sink.
pub fn Has_Renderer_Sink(
	Shell: &str,

	Workbench: &str,

	ExtensionHost: &str,

	Transport: &str,
) -> bool {
	Renderer_Shells.iter().any(|Each| *Each == Shell)
		&& Renderer_Workbenches.iter().any(|Each| *Each == Workbench)
		&& Renderer_Extension_Hosts.iter().any(|Each| *Each == ExtensionHost)
		&& Renderer_Transports.iter().any(|Each| *Each == Transport)
}

/// Every route/preset row with no renderer relay sink, in canonical order.
pub fn NoSink_Routes() -> Vec<NoSinkRow> {
	let mut Names: Vec<&'static str> = crate::Domain::Route::Routes::Rows::Fn()
		.into_iter()
		.map(|(Name, _)| Name)
		.collect();

	for Preset in crate::Domain::Route::Routes::All_Presets::Fn() {
		if !Names.contains(&Preset.Name) {
			Names.push(Preset.Name);
		}
	}

	let mut Out: Vec<NoSinkRow> = Vec::new();

	for Name in Names {
		let Some(Shape) = crate::Domain::Route::Routes::Shape_Of::Fn(Name) else {
			continue;
		};

		if Has_Renderer_Sink(
			&Shape.Shell,
			&Shape.Workbench,
			&Shape.ExtensionHost,
			&Shape.Transport,
		) {
			continue;
		}

		Out.push(NoSinkRow {
			Route: Name,
			Shell: Shape.Shell,
			Workbench: Shape.Workbench,
			ExtensionHost: Shape.ExtensionHost,
			Transport: Shape.Transport,
			ReplyPolicy: super::Mapping::ReplyPolicy::Enum::RefuseNoRenderer,
			Reason: Reason_No_Renderer_Sink,
		});
	}

	Out
}

/// The typed reason of a Node runtime builtin module surface.
pub const Reason_Node_Builtin: &str = "NodeBuiltinModule";

/// One typed Node runtime builtin module surface row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeBuiltinRow {
	/// Node builtin module name (`Node/<Module>`).
	pub Module: &'static str,

	/// Typed reason.
	pub Reason: &'static str,
}

/// Node runtime builtin module surfaces the renderer can call through Node.
pub const NodeBuiltins: &[NodeBuiltinRow] = &[
	NodeBuiltinRow { Module: "child_process", Reason: Reason_Node_Builtin },
	NodeBuiltinRow { Module: "crypto", Reason: Reason_Node_Builtin },
	NodeBuiltinRow { Module: "fs", Reason: Reason_Node_Builtin },
	NodeBuiltinRow { Module: "http", Reason: Reason_Node_Builtin },
	NodeBuiltinRow { Module: "net", Reason: Reason_Node_Builtin },
	NodeBuiltinRow { Module: "os", Reason: Reason_Node_Builtin },
	NodeBuiltinRow { Module: "worker_threads", Reason: Reason_Node_Builtin },
];

#[cfg(test)]
mod Test {
	/// A renderer shell with a renderer workbench has a sink; browser, worker
	/// and server shapes do not.
	#[test]
	fn renderer_sink_predicate_covers_route_shapes() {
		assert!(super::Has_Renderer_Sink(
			"Tauri",
			"Static",
			"CocoonNode",
			"TauriIPC"
		));

		assert!(!super::Has_Renderer_Sink(
			"Browser",
			"Bundled",
			"CocoonNode",
			"WebSocketDirect"
		));

		assert!(!super::Has_Renderer_Sink(
			"Tauri",
			"Static",
			"WebWorker",
			"TauriIPC"
		));

		assert!(!super::Has_Renderer_Sink(
			"Tauri",
			"Server",
			"ServerNode",
			"ServerWS"
		));
	}

	/// Every derived no-sink row carries the typed refusal reply policy and a
	/// non-empty route name; the route table is the only source.
	#[test]
	fn no_sink_rows_carry_typed_refusal_policy() {
		let Rows = super::NoSink_Routes();

		assert!(!Rows.is_empty(), "routes without a renderer sink exist");

		for Row in &Rows {
			assert!(!Row.Route.is_empty());

			assert_eq!(
				Row.ReplyPolicy,
				super::super::Mapping::ReplyPolicy::Enum::RefuseNoRenderer
			);

			assert_eq!(Row.Reason, super::Reason_No_Renderer_Sink);

			assert!(!super::Has_Renderer_Sink(
				Row.Shell,
				Row.Workbench,
				Row.ExtensionHost,
				Row.Transport
			));
		}
	}

	/// Builtin rows are unique and carry the typed builtin reason.
	#[test]
	fn node_builtins_are_unique_and_typed() {
		for (Index, Row) in super::NodeBuiltins.iter().enumerate() {
			assert!(!Row.Module.is_empty());

			assert_eq!(Row.Reason, super::Reason_Node_Builtin);

			assert!(
				!super::NodeBuiltins
					.iter()
					.skip(Index + 1)
					.any(|Each| Each.Module == Row.Module)
			);
		}
	}
}
