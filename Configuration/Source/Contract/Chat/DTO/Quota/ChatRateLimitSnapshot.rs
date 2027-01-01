//! # Chat::DTO::Quota::ChatRateLimitSnapshot: One category's rate-limit snapshot

/// One category's rate-limit snapshot.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuotaChatRateLimitSnapshot {
	/// The percentage remaining.
	pub PercentRemaining: f64,

	/// Whether the rate limit is unlimited.
	pub Unlimited: bool,

	/// The reset date, when one is known.
	pub ResetDate: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
