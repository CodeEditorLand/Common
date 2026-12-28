//! # Transport::Response::Error::Error: Struct implementation

impl std::error::Error for Struct {}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::Strategy::Code;

use super::Struct;
