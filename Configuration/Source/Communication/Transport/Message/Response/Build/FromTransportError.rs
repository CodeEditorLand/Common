//! # Transport::Response::FromTransportError: Struct method

impl MessageResponseRow {
	/// Creates a new error response from a transport error.
	pub fn FromTransportError(
		CorrelationID: Correlation::TimeCorrelationType,

		TransportError: &crate::Transport::Error::MessageErrorRow,
	) -> Self {
		Self::Failure(
			CorrelationID,
			Error::ResponseErrorRow {
				Code: TransportError.Code,
				Details: BBTreeMap::new(),
				Message: TransportError.Message.clone(),
			},
			None,
		)
	}
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Strategy, Timestamp};
use super::super::{Error, MessageResponseRow};
