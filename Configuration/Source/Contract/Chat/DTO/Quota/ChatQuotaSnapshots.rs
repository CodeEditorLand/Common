//! # Chat::DTO::Quota::ChatQuotaSnapshots: The quota snapshot data covering all categories

/// The quota snapshot data covering all categories.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The reset date, when one is known.
	pub ResetDate:Option<String>,

	/// Whether the reset date carries a time component.
	pub ResetDateHasTime:Option<bool>,

	/// Whether usage-based billing is active.
	pub UsageBasedBilling:Option<bool>,

	/// Whether the plan can be upgraded.
	pub CanUpgradePlan:Option<bool>,

	/// The chat quota snapshot.
	pub Chat:Option<super::ChatQuotaSnapshot::Struct>,

	/// The completions quota snapshot.
	pub Completions:Option<super::ChatQuotaSnapshot::Struct>,

	/// The premium-chat quota snapshot.
	pub PremiumChat:Option<super::ChatQuotaSnapshot::Struct>,

	/// Whether additional usage is enabled.
	pub AdditionalUsageEnabled:Option<bool>,

	/// The additional usage count.
	pub AdditionalUsageCount:Option<u32>,

	/// The session rate-limit snapshot.
	pub SessionRateLimit:Option<super::ChatRateLimitSnapshot::Struct>,

	/// The weekly rate-limit snapshot.
	pub WeeklyRateLimit:Option<super::ChatRateLimitSnapshot::Struct>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
