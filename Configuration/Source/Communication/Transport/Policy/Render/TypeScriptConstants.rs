//! # Transport::Policy::Render::TypeScriptConstants: render the compact generated TypeScript scalar constants module
//!
//! ## Contract
//!
//! - `Fn() -> String`: renders `TransportPolicy/Constants.ts` with the authored
//!   frame, queue, budget, timeout, field and Mist reconnect schedule constants
//!   read from `Policy::Limit` and `Policy::Wire`, composed through
//!   `Syntactic::TypeScript::Emit::Module` from typed `Const` sections and
//!   printed by OXC.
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
	const Header: &str = r#"/**
 * # TransportPolicy/Constants: generated transport framing, queue, budget, timeout, field and Mist reconnect schedule constants.
 *
 * Projected from `Common::Transport::Policy` by Common's build script; consume
 * through `@codeeditorland/common/Generated/TransportPolicy/Constants.js`.
 * Do not edit by hand. The main `TransportPolicy.ts` projection re-exports this
 * module so existing consumers keep one import path.
 */

"#;

	let Mist_Reconnect_Backoff_Steps: Vec<Value> = Limit::Mist::ReconnectBase::Const
		.iter()
		.map(|Each| Value::Number(*Each as f64))
		.chain(std::iter::once(Value::Number(
			Limit::Mist::ReconnectCap::Const as f64,
		)))
		.collect();

	let Sections = vec![
		Section::Text(Header),
		Section::Const("gRPC_FRAME_HEADER_BYTES", true, None, None, Value::Number(Limit::Frame::HeaderBytes::Const as f64)),
		Section::Const("gRPC_FRAME_LENGTH_OFFSET", true, None, None, Value::Number(Limit::Frame::LengthOffset::Const as f64)),
		Section::Const("gRPC_FRAME_LENGTH_BYTES", true, None, None, Value::Number(Limit::Frame::LengthBytes::Const as f64)),
		Section::Const("gRPC_FRAME_FLAG_MESSAGE", true, None, None, Value::Number(Limit::Frame::FlagMessage::Const as f64)),
		Section::Const("gRPC_FRAME_FLAG_TRAILERS", true, None, None, Value::Number(Limit::Frame::FlagTrailers::Const as f64)),
		Section::Const("gRPC_FRAME_FLAG_END_STREAM", true, None, None, Value::Number(Limit::Frame::FlagEndStream::Const as f64)),
		Section::Const("LENGTH_PREFIX_HEADER_BYTES", true, None, None, Value::Number(Limit::Frame::LengthPrefixHeaderBytes::Const as f64)),
		Section::Const("gRPC_SINK_CAPACITY", true, None, None, Value::Number(Limit::gRPC::Capacity::SinkCapacity::Const as f64)),
		Section::Const("gRPC_MAX_CONNECTIONS", true, None, None, Value::Number(Limit::gRPC::Capacity::MaxConnections::Const as f64)),
		Section::Const("gRPC_MAX_PENDING_REQUESTS", true, None, None, Value::Number(Limit::gRPC::Capacity::MaxPendingRequests::Const as f64)),
		Section::Const("gRPC_MAX_REVERSE_TASKS", true, None, None, Value::Number(Limit::gRPC::Capacity::MaxReverseTasks::Const as f64)),
		Section::Const("gRPC_MAX_MESSAGE_BYTES", true, None, None, Value::Number(Limit::gRPC::Capacity::MaxMessageBytes::Const as f64)),
		Section::Const("gRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS", true, None, None, Value::Number(Limit::gRPC::Budget::DefaultRequestTimeoutMilliseconds::Const as f64)),
		Section::Const("gRPC_CONNECT_BUDGET_MILLISECONDS", true, None, None, Value::Number(Limit::gRPC::Budget::ConnectBudgetMilliseconds::Const as f64)),
		Section::Const("gRPC_CONNECTION_TIMEOUT_MILLISECONDS", true, None, None, Value::Number(Limit::gRPC::Budget::ConnectionTimeoutMilliseconds::Const as f64)),
		Section::Const("gRPC_CANCEL_BUDGET_MILLISECONDS", true, None, None, Value::Number(Limit::gRPC::Budget::CancelBudgetMilliseconds::Const as f64)),
		Section::Const("gRPC_NOTIFY_BUDGET_MILLISECONDS", true, None, None, Value::Number(Limit::gRPC::Budget::NotifyBudgetMilliseconds::Const as f64)),
		Section::Const("gRPC_NOTIFICATION_QUEUE_CAPACITY", true, None, None, Value::Number(Limit::gRPC::Capacity::NotificationQueueCapacity::Const as f64)),
		Section::Const("TAURI_OUTBOUND_QUEUE_CAPACITY", true, None, None, Value::Number(Limit::Tauri::OutboundQueueCapacity::Const as f64)),
		Section::Const("TAURI_COALESCE_CAPACITY", true, None, None, Value::Number(Limit::Tauri::CoalesceCapacity::Const as f64)),
		Section::Const("TAURI_COALESCE_WINDOW_MILLISECONDS", true, None, None, Value::Number(Limit::Tauri::CoalesceWindowMilliseconds::Const as f64)),
		Section::Const("TAURI_COALESCE_MAX_ITEMS", true, None, None, Value::Number(Limit::Tauri::CoalesceMaxItems::Const as f64)),
		Section::Const("TAURI_COALESCE_MAX_BYTES", true, None, None, Value::Number(Limit::Tauri::CoalesceMaxBytes::Const as f64)),
		Section::Const(
			"MIST_RECONNECT_BACKOFF_STEPS_MILLISECONDS",
			true,
			None,
			None,
			Value::AsConst(Box::new(Value::Array(Mist_Reconnect_Backoff_Steps))),
		),
		Section::Const("TAURI_REQUEST_COMMAND", true, None, None, Value::String(Wire::Tauri::Command::RequestCommand::Const.to_string())),
		Section::Const("TAURI_RECEIVE_COMMAND", true, None, None, Value::String(Wire::Tauri::Command::ReceiveCommand::Const.to_string())),
		Section::Const("TAURI_CHANNEL_FRAME_COMMAND", true, None, None, Value::String(Wire::Tauri::Command::ChannelFrameCommand::Const.to_string())),
		Section::Const("TAURI_CANCEL_CHANNEL", true, None, None, Value::String(Wire::Tauri::Envelope::CancelChannel::Const.to_string())),
		Section::Const("TAURI_CANCEL_KIND", true, None, None, Value::String(Wire::Tauri::Envelope::CancelKind::Const.to_string())),
		Section::Const("TAURI_CANCEL_TYPE", true, None, None, Value::String(Wire::Tauri::Envelope::CancelType::Const.to_string())),
		Section::Const("TAURI_CORRELATION_FIELD", true, None, None, Value::String(Wire::Tauri::Field::Request::CorrelationField::Const.to_string())),
		Section::Const("TAURI_METHOD_FIELD", true, None, None, Value::String(Wire::Tauri::Field::Request::MethodField::Const.to_string())),
		Section::Const("TAURI_PARAMETERS_FIELD", true, None, None, Value::String(Wire::Tauri::Field::Request::ParametersField::Const.to_string())),
		Section::Const("TAURI_ORIGIN_FIELD", true, None, None, Value::String(Wire::Tauri::Field::Request::OriginField::Const.to_string())),
		Section::Const("TAURI_CANCEL_CHANNEL_FIELD", true, None, None, Value::String(Wire::Tauri::Field::Cancel::CancelChannelField::Const.to_string())),
		Section::Const("TAURI_CANCEL_KIND_FIELD", true, None, None, Value::String(Wire::Tauri::Field::Cancel::CancelKindField::Const.to_string())),
		Section::Const("TAURI_CANCEL_TYPE_FIELD", true, None, None, Value::String(Wire::Tauri::Field::Cancel::CancelTypeField::Const.to_string())),
		Section::Const("TAURI_CANCEL_CORRELATION_FIELD", true, None, None, Value::String(Wire::Tauri::Field::Cancel::CancelCorrelationField::Const.to_string())),
		Section::Const("TAURI_CANCEL_REASON_FIELD", true, None, None, Value::String(Wire::Tauri::Field::Cancel::CancelReasonField::Const.to_string())),
		Section::Const("WEB_SOCKET_ID_FIELD", true, None, None, Value::String(Wire::WebSocket::IDField::Const.to_string())),
		Section::Const("WEB_SOCKET_METHOD_FIELD", true, None, None, Value::String(Wire::WebSocket::MethodField::Const.to_string())),
		Section::Const("WEB_SOCKET_PARAMETERS_FIELD", true, None, None, Value::String(Wire::WebSocket::ParametersField::Const.to_string())),
		Section::Const("WEB_SOCKET_RESULT_FIELD", true, None, None, Value::String(Wire::WebSocket::ResultField::Const.to_string())),
		Section::Const("WEB_SOCKET_ERROR_FIELD", true, None, None, Value::String(Wire::WebSocket::ErrorField::Const.to_string())),
	];

	Module::Fn(Sections).expect("Transport::Policy TypeScript constants module renders")
}

use Syntactic::TypeScript::{
	Emit::{Module, Section},
	Model::Value::ModelValueEnum as Value,
};

use super::super::{Limit, Wire};
