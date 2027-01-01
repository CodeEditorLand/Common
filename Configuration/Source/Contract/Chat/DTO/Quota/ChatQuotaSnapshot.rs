//! # Chat::DTO::Quota::ChatQuotaSnapshot: One category's quota snapshot

/// One category's quota snapshot.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuotaChatQuotaSnapshot {
	/// The percentage of quota remaining.
	pub PercentRemaining: f64,

	/// Whether the quota is unlimited.
	pub Unlimited: bool,

	/// Whether the category has a quota.
	pub HasQuota: Option<bool>,

	/// The reset timestamp, when one is known.
	pub ResetAt: Option<u64>,

	/// Whether usage-based billing is active.
	pub UsageBasedBilling: Option<bool>,

	/// The entitlement amount, when known.
	pub Entitlement: Option<f64>,

	/// The remaining quota, when known.
	pub QuotaRemaining: Option<f64>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
