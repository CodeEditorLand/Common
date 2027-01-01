//! # Transport::Response::Error::Error: Struct implementation

impl std::error::Error for ResponseErrorRow {}

use serde::{Deserialize, Serialize};

use crate::Transport::Strategy::Code;

use super::ResponseErrorRow;
