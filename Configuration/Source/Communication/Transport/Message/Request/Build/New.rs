//! # Transport::Request::New: Struct method

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Transport::{Correlation, Timestamp, Type};
use crate::Transport::{
	Correlation::Generator::Trait as _,
	Timestamp::Generator::Trait as _,
};

use super::super::Struct;

impl Struct {
	/// Creates a new request with the given method.
	pub fn New(Method:impl Into<String>) -> Self {
	Self {
		CorrelationIdentifier:Some(Correlation::UUID::Struct::Generate()),

		CreatedAt:Timestamp::System::Struct::Now(),

		Metadata:HashMap::new(),

		Method:Method.into(),

		Payload:Vec::new(),

		TransportHint:None,
	}
	}
}
