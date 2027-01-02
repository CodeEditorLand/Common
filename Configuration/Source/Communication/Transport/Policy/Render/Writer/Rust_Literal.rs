//! # Transport::Policy::Render::Writer::Rust_Literal: parse one quoted Rust string literal for token interpolation

/// Parse one quoted Rust string literal through the canonical literal owner.
pub fn Fn(Value: &str) -> syn::LitStr {
	syn::parse_str::<syn::LitStr>(&Hosted::Code::Literal::Fn(Value))
		.expect("Hosted::Code::Literal produces one Rust string literal")
}
