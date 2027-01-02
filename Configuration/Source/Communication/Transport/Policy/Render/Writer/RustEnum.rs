//! # Transport::Policy::Render::Writer::RustEnum: render one generated Rust enum with All and As_Str

/// Render one generated Rust enum with `All` and `As_Str` as `quote!` tokens.
pub fn Fn(Name: &str, Variants: &[(&str, &str)]) -> TokenStream {
	let Name_Ident = Hosted::Code::Ident::Fn(Name);

	let Variants_Ident: Vec<Ident> = Variants
		.iter()
		.map(|(Variant, _)| Hosted::Code::Ident::Fn(Variant))
		.collect();

	let All_Items: Vec<TokenStream> = Variants
		.iter()
		.map(|(Variant, _)| {
			let Variant_Ident = Hosted::Code::Ident::Fn(Variant);

			quote! { #Name_Ident::#Variant_Ident }
		})
		.collect();

	let Arms: Vec<TokenStream> = Variants
		.iter()
		.map(|(Variant, Text)| {
			let Variant_Ident = Hosted::Code::Ident::Fn(Variant);

			let Spelling = super::Rust_Literal::Fn(Text);

			quote! { #Name_Ident::#Variant_Ident => #Spelling }
		})
		.collect();

	quote! {
		#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
		pub enum #Name_Ident {
			#(#Variants_Ident),*
		}

		impl #Name_Ident {
			/// Every value in table order.
			pub const All:&'static [#Name_Ident] = &[ #(#All_Items),* ];

			/// Canonical spelling.
			pub const fn As_Str(self) -> &'static str {
				match self {
					#(#Arms),*
				}
			}
		}
	}
}

use proc_macro2::{Ident, TokenStream};

use quote::quote;
