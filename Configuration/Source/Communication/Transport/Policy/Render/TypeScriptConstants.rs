//! # Transport::Policy::Render::TypeScriptConstants: render the compact generated TypeScript scalar constants module
//!
//! ## Contract
//!
//! - `Fn() -> String`: renders `TransportPolicy/Constants.ts` with the authored
//!   frame, queue, budget, timeout and field constants.
//!
//! ## Limits
//!
//! - Emits TypeScript source only; does not read or write files.

/// Render the generated TypeScript transport-policy scalar constants module.
///
/// The frame, queue, budget, timeout and field constants are the only part of
/// the policy that constant-only consumers need; emitting them as a separate
/// generated module keeps those consumers off the policy tables. The main
/// TransportPolicy.ts projection re-exports this module so existing consumers
/// keep one import path.
pub fn Fn() -> String {
	let mut Out = String::new();

	Out.push_str("/**\n * # TransportPolicy/Constants: generated transport framing, queue, budget, timeout and field constants.\n *\n * Projected from `Common::Transport::Policy` by Common's build script; consume\n * through `@codeeditorland/common/Generated/TransportPolicy/Constants.js`.\n * Do not edit by hand. The main `TransportPolicy.ts` projection re-exports this\n * module so existing consumers keep one import path.\n */\n\n");

	Out.push_str(
		r#"export const gRPC_FRAME_HEADER_BYTES = 5;

export const gRPC_FRAME_LENGTH_OFFSET = 1;

export const gRPC_FRAME_LENGTH_BYTES = 4;

export const gRPC_FRAME_FLAG_MESSAGE = 0;

export const gRPC_FRAME_FLAG_TRAILERS = 0x80;

export const gRPC_FRAME_FLAG_END_STREAM = 2;

export const LENGTH_PREFIX_HEADER_BYTES = 4;

export const gRPC_SINK_CAPACITY = 1024;

export const gRPC_MAX_CONNECTIONS = 100;

export const gRPC_MAX_PENDING_REQUESTS = 4096;

export const gRPC_MAX_REVERSE_TASKS = 64;

export const gRPC_MAX_MESSAGE_BYTES = 4 * 1024 * 1024;

export const gRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS = 5_000;

export const gRPC_CONNECT_BUDGET_MILLISECONDS = 30_000;

export const gRPC_CONNECTION_TIMEOUT_MILLISECONDS = 30_000;

export const gRPC_CANCEL_BUDGET_MILLISECONDS = 1_000;

export const gRPC_NOTIFY_BUDGET_MILLISECONDS = 5_000;

export const gRPC_NOTIFICATION_QUEUE_CAPACITY = 1024;

export const TAURI_OUTBOUND_QUEUE_CAPACITY = 1024;

export const TAURI_COALESCE_CAPACITY = 4096;

export const TAURI_COALESCE_WINDOW_MILLISECONDS = 8;

export const TAURI_COALESCE_MAX_ITEMS = 4096;

export const TAURI_COALESCE_MAX_BYTES = 8 * 1024 * 1024;

export const TAURI_REQUEST_COMMAND = "MountainIPCInvoke";

export const TAURI_RECEIVE_COMMAND = "MountainIPCReceiveMessage";

export const TAURI_CHANNEL_FRAME_COMMAND = "MountainChannelFrame";

export const TAURI_CANCEL_CHANNEL = "wind";

export const TAURI_CANCEL_KIND = "Cancel";

export const TAURI_CANCEL_TYPE = "cancel";

export const TAURI_CORRELATION_FIELD = "correlationID";

export const TAURI_METHOD_FIELD = "method";

export const TAURI_PARAMETERS_FIELD = "params";

export const TAURI_ORIGIN_FIELD = "Origin";

export const TAURI_CANCEL_CHANNEL_FIELD = "channel";

export const TAURI_CANCEL_KIND_FIELD = "Kind";

export const TAURI_CANCEL_TYPE_FIELD = "Type";

export const TAURI_CANCEL_CORRELATION_FIELD = "CorrelationID";

export const TAURI_CANCEL_REASON_FIELD = "Reason";

export const WEB_SOCKET_ID_FIELD = "id";

export const WEB_SOCKET_METHOD_FIELD = "method";

export const WEB_SOCKET_PARAMETERS_FIELD = "params";

export const WEB_SOCKET_RESULT_FIELD = "result";

export const WEB_SOCKET_ERROR_FIELD = "error";"#,
	);

	Out
}
