//! # Transport::Selector::Admission::Test::UnavailableIsRefused: a transport absent from the context's available set is refused

/// A transport absent from the context's available set is refused.
#[test]
fn Fn() {
	let Context = Native::Fn(
		Requirement::Struct::default(),
		Constraints::Struct::default(),
		vec![Type::Enum::gRPC],
	);

	assert!(matches!(Decide(Type::Enum::IPC, &Context), Enum::Refused(_)));

	assert_eq!(Decide(Type::Enum::gRPC, &Context), Enum::Eligible);
}

use super::super::Decide::Fn as Decide;
use super::super::Enum;
use super::Support::Native;
use crate::Transport::{
	Environment::{Constraints, Requirement},
	Type,
};
