//! # Transport::Response::Error::Error: Struct implementation

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Transport::Strategy::Code;

use super::Struct;

impl std::error::Error for Struct {}
