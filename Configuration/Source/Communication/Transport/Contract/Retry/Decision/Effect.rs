//! # Transport::Retry::Decision::Effect: what an operation does to the resource it names

/// What an operation does to the resource it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionEffectEnum {

	/// A read: repeating it is safe.
	ReadOnly,

	/// A write, create, delete or other mutation.
	Mutating,

	/// The operation has not declared its effect.
	Unknown,
}
