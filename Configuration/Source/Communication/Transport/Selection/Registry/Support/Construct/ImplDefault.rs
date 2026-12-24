//! # Transport::Registry::Default: Struct implementation

use std::{collections::HashMap, sync::Arc, time::Duration};
use crate::Transport::{
	Config, Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Error, Request, Response, Selector,
	Strategy::{Capabilities, Metrics, Trait as StrategyTrait},
	Type,
};

use crate::Transport::Registry::Struct;

impl Default for Struct {
	fn default() -> Self { Self::New() }
}
