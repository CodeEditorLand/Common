//! # Transport::Manifest::Entry::Reference::HandlerRef::New: a handler reference with the given wire, module and function

impl super::ReferenceHandlerRef {
	/// A handler reference with the given wire, module and function.
	pub fn New(
		Wire: impl Into<String>,

		Module: impl Into<String>,

		Function: impl Into<String>,
	) -> Self {
		Self {
			Wire: Wire.into(),

			Module: Module.into(),

			Function: Function.into(),
		}
	}
}
