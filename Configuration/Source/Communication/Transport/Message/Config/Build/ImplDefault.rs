//! # Transport::Config::Default: Struct implementation

impl Default for MessageConfiguration {
	fn default() -> Self {
		Self {
			AllowedTransports: Vec::new(),

			CircuitBreakerFailureThreshold: 5,

			CircuitBreakerResetTimeout: Duration::from_secs(60),

			DefaultTimeout: Duration::from_secs(30),

			ForbiddenTransports: Vec::new(),

			HealthCheckInterval: Duration::from_secs(30),

			HealthChecksEnabled: true,

			MaximumRetries: 3,

			MetricsEnabled: true,

			RetryBaseDelay: Duration::from_millis(100),

			RetryJitterEnabled: true,

			RetryMaximumDelay: Duration::from_secs(10),

			TransportConfigurations: BBTreeMap::new(),
		}
	}
}

use std::time::Duration;

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use crate::Transport::Type;
use super::super::MessageConfiguration;
