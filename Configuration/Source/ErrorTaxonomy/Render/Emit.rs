//! # Common::ErrorTaxonomy::Render::Emit: shared typed-section helpers for the ErrorTaxonomy TypeScript renderers

/// One named OXC type tail (`ErrorCode`, `Readonly<Record<string, string>>`).
pub(crate) fn Named(Text: &str) -> Type {
	Type::Named(Text.to_string())
}

/// One readonly interface property row.
pub(crate) fn Property(Name: &str, Type: Type, Optional: bool) -> Type_Member_Row {
	Section::Property(Name, Type, Optional, true, None)
}

/// One function declaration section whose body is authored static TypeScript
/// parsed into an OXC `FunctionBody` and printed by the typed function leaf.
pub(crate) fn Helper<'a>(
	Allocator: &'a Allocator,
	Name: &str,
	Export: bool,
	Params: &[Function_Param],
	Return_Type: &str,
	Statements: &str,
) -> ModuleSection {
	Section::Function(
		Name,
		Export,
		None,
		Params,
		Some(Return_Type),
		Body_Of(Allocator, Statements),
		Allocator,
	)
}

/// Parse one authored static helper body as an OXC `FunctionBody`: the
/// statements are wrapped in one arrow block expression, parsed through the
/// shared OXC expression boundary and unwrapped. The typed `Section::Function`
/// leaf owns the declaration shell and prints the body through OXC; no
/// statement text is hand-assembled into the generated module.
pub(crate) fn Body_Of<'a>(Allocator: &'a Allocator, Statements: &str) -> FunctionBody<'a> {
	let Source = Allocator.alloc_str(&format!("() => {{\n{Statements}\n}}"));

	let Parsed = Parse_Expression(Allocator, Source, SourceType::ts())
		.unwrap_or_else(|_| panic!("ErrorTaxonomy helper body parses"));

	let Expression::ArrowFunctionExpression(Arrow) = Parsed else {
		panic!("ErrorTaxonomy helper body is one arrow function");
	};

	let ArrowFunctionBody::FunctionBody(Body) = Arrow.unbox().body else {
		panic!("ErrorTaxonomy helper body has a block body");
	};

	Body.unbox()
}

use Syntactic::TypeScript::{
	Emit::{Declaration::Param::Function_Param, Section},
	Model::{
		Declare::Type_Member::DeclareType_Member as Type_Member_Row,
		Module::Section::ModuleSection,
		Type::TypeScriptModelEnum as Type,
	},
	Oxc::{
		Allocator, SourceType,
		Ast::ast::{ArrowFunctionBody, Expression, FunctionBody},
	},
	Parse::Expression::Fn as Parse_Expression,
};