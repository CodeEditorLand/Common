//! # Transport::Policy::Render::Writer::TypeScriptEnum: append one generated TypeScript enum object and type alias

/// Append one generated TypeScript enum object and type alias.
pub fn Fn(
	Out: &mut String,

	Name: &str,

	Variants: &[(&str, &str)],
) {
	Out.push_str("export const ");

	Out.push_str(Name);

	Out.push_str(" = {\n");

	for (Variant, Text) in Variants {
		Out.push('\t');

		Out.push_str(Variant);

		Out.push_str(": \"");

		Out.push_str(&Hosted::Escape::Rust::Fn(Text));

		Out.push_str("\",\n\n");
	}

	Out.push_str("} as const;\n\n");

	Out.push_str("export type ");

	Out.push_str(Name);

	Out.push_str(" = (typeof ");

	Out.push_str(Name);

	Out.push_str(")[keyof typeof ");

	Out.push_str(Name);

	Out.push_str("];\n\n");
}
