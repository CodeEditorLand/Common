//! # Transport::Manifest::Entry::Policy::Cancellation::ImplDefault: Default is no cancellation

impl Default for super::Struct {

	fn default() -> Self { Self { Supported:false, Method:String::new() } }
}
