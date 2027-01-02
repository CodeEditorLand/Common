//! # Transport::Policy::Validate::Table: validate the authored policy tables
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: refuses an empty schema, version or owner, a
//!   missing or out-of-order carrier row, an inconsistent capacity, an empty or
//!   repeated envelope field role, an empty or repeated coalescing channel, a
//!   non-positive limit and an inconsistent gRPC frame header layout; returns
//!   the first refusal.
//!
//! ## Limits
//!
//! - Pure validation; no I/O and no mutation of the authored rows.

/// Validate the authored policy tables.
///
/// # Errors
///
/// Returns a refusal naming the first inconsistent row.
pub fn Fn() -> Result<(), String> {
	if Schema::Const.is_empty()
		|| Version::Const.is_empty()
		|| Owner::Const.is_empty()
	{
		return Err(String::from(
			"transport policy: schema, version and owner must be non-empty",
		));
	}

	if TransportCarrierPolicy::Table::Const.len()
		!= TransportCarrier::Enum::All.len()
	{
		return Err(String::from(
			"transport policy: one carrier policy row is required per carrier",
		));
	}

	for (Index, Row) in TransportCarrierPolicy::Table::Const.iter().enumerate()
	{
		if Row.TransportCarrier != TransportCarrier::Enum::All[Index] {
			return Err(format!(
				"transport policy: carrier row {} is out of order",
				Row.TransportCarrier.As_Str()
			));
		}

		if Row.Backpressure == Backpressure::Enum::None && Row.Capacity != 0 {
			return Err(format!(
				"transport policy: carrier {} has capacity without backpressure",
				Row.TransportCarrier.As_Str()
			));
		}

		if Row.Backpressure != Backpressure::Enum::None && Row.Capacity == 0 {
			return Err(format!(
				"transport policy: carrier {} has backpressure without capacity",
				Row.TransportCarrier.As_Str()
			));
		}
	}

	let mut SeenFields: Vec<(TransportCarrier::Enum, FieldRole::Enum)> =
		Vec::new();

	for Row in EnvelopeField::Table::Const {
		if Row.Field.is_empty() || Row.Type.is_empty() {
			return Err(format!(
				"transport policy: carrier {} has an empty envelope field",
				Row.TransportCarrier.As_Str()
			));
		}

		if SeenFields.contains(&(Row.TransportCarrier, Row.Role)) {
			return Err(format!(
				"transport policy: carrier {} repeats field role {}",
				Row.TransportCarrier.As_Str(),
				Row.Role.As_Str()
			));
		}

		SeenFields.push((Row.TransportCarrier, Row.Role));
	}

	if CoalescingPolicy::Table::Const.is_empty() {
		return Err(String::from(
			"transport policy: at least one coalescing row is required",
		));
	}

	let mut SeenChannels: Vec<&str> = Vec::new();

	for Row in CoalescingPolicy::Table::Const {
		if Row.Channel.is_empty() {
			return Err(String::from(
				"transport policy: coalescing channel must be non-empty",
			));
		}

		if SeenChannels.contains(&Row.Channel) {
			return Err(format!(
				"transport policy: coalescing channel {} is repeated",
				Row.Channel
			));
		}

		if Row.Capacity == 0
			|| Row.WindowMilliseconds == 0
			|| Row.MaxItems == 0
			|| Row.MaxBytes == 0
		{
			return Err(format!(
				"transport policy: coalescing channel {} has a zero bound",
				Row.Channel
			));
		}

		SeenChannels.push(Row.Channel);
	}

	if Limit::Frame::HeaderBytes::Const
		!= Limit::Frame::LengthOffset::Const + Limit::Frame::LengthBytes::Const
	{
		return Err(String::from(
			"transport policy: gRPC frame header layout is inconsistent",
		));
	}

	if Limit::Frame::LengthPrefixHeaderBytes::Const == 0
		|| Limit::gRPC::Capacity::SinkCapacity::Const == 0
		|| Limit::gRPC::Capacity::MaxConnections::Const == 0
		|| Limit::gRPC::Capacity::MaxPendingRequests::Const == 0
		|| Limit::gRPC::Capacity::MaxReverseTasks::Const == 0
		|| Limit::gRPC::Capacity::MaxMessageBytes::Const == 0
		|| Limit::gRPC::Budget::DefaultRequestTimeoutMilliseconds::Const == 0
		|| Limit::gRPC::Budget::ConnectBudgetMilliseconds::Const == 0
		|| Limit::gRPC::Budget::ConnectionTimeoutMilliseconds::Const == 0
		|| Limit::gRPC::Budget::CancelBudgetMilliseconds::Const == 0
		|| Limit::gRPC::Budget::NotifyBudgetMilliseconds::Const == 0
		|| Limit::gRPC::Capacity::NotificationQueueCapacity::Const == 0
		|| Limit::Tauri::OutboundQueueCapacity::Const == 0
		|| Limit::Tauri::CoalesceCapacity::Const == 0
		|| Limit::Tauri::CoalesceWindowMilliseconds::Const == 0
		|| Limit::Tauri::CoalesceMaxItems::Const == 0
		|| Limit::Tauri::CoalesceMaxBytes::Const == 0
		|| Limit::Mist::ReconnectBase::Const.iter().any(|Each| *Each == 0)
		|| Limit::Mist::ReconnectCap::Const == 0
	{
		return Err(String::from(
			"transport policy: every limit must be positive",
		));
	}

	Ok(())
}

use super::super::{
	Identity::{Owner, Schema, Version},
	Limit,
	Row::{CoalescingPolicy, EnvelopeField, TransportCarrierPolicy},
	Vocabulary::{Backpressure, FieldRole, TransportCarrier},
};
