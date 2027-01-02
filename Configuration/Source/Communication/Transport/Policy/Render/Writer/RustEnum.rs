//! # Transport::Policy::Render::Writer::RustEnum: append one generated Rust enum with All and As_Str

/// Append one generated Rust enum with `All` and `As_Str`.
pub fn Fn(Out: &mut String, Name: &str, Variants: &[(&str, &str)]) {
	Out.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n");

	Out.push_str("pub enum ");

	Out.push_str(Name);

	Out.push_str(" {\n");

	for (Variant, _) in Variants {
		Out.push('\t');

		Out.push_str(Variant);

		Out.push_str(",\n\n");
	}

	Out.push_str("}\n\n");

	Out.push_str("impl ");

	Out.push_str(Name);

	Out.push_str(
		" {\n\t/// Every value in table order.\n\tpub const All:&'static [",
	);

	Out.push_str(Name);

	Out.push_str("] = &[\n");

	for (Variant, _) in Variants {
		Out.push_str("\t\t");

		Out.push_str(Name);

		Out.push_str("::");

		Out.push_str(Variant);

		Out.push_str(",\n\n");
	}

	Out.push_str("\t];\n\n\t/// Canonical spelling.\n\tpub const fn As_Str(self) -> &'static str {\n\t\tmatch self {\n");

	for (Variant, Text) in Variants {
		Out.push_str("\t\t\t");

		Out.push_str(Name);

		Out.push_str("::");

		Out.push_str(Variant);

		Out.push_str(" => \"");

		Out.push_str(&Hosted::Escape::Rust::Fn(Text));

		Out.push_str("\",\n\n");
	}

	Out.push_str("\t\t}\n\t}\n}\n\n");
}
