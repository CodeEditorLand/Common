//! # Transport::Policy::Render::Writer::RustColumn: render one packed Rust numeric column

/// Render one packed `u32` numeric column declaration as `quote!` tokens.
pub fn Fn(Name: &str, Values: &[u32]) -> TokenStream {
	let Name_Ident = Hosted::Code::Ident::Fn(Name);

	let Literals: Vec<proc_macro2::Literal> = Values
		.iter()
		.map(|Value| proc_macro2::Literal::u32_unsuffixed(*Value))
		.collect();

	quote! {
		const #Name_Ident:&[u32] = &[ #(#Literals),* ];
	}
}

use proc_macro2::TokenStream;

use quote::quote;
