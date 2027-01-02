//! # Route::Project::ProfileRoutes: Renders Wind's `ProfileRoutes.ts` projection: every build profile mapped

/// Renders Wind's `ProfileRoutes.ts` projection: every build profile mapped
/// onto its representative route id through typed `Syntactic::TypeScript::Emit`
/// sections: the authored header, Container import, `RouteRowBody`/`RouteRowKind`
/// interfaces, `RouteRow` alias, `CreateRouteRow` OXC arrow, `RouteOrigin` const,
/// typed row table, `Object.fromEntries` map callback and default export.
pub fn Fn() -> String {
	let Source = "Common::Domain::Route::Routes";

	let Header_Text = Header::Fn(
		"Wind/Source/Configuration/Route/Value/ProfileRoutes.ts",
		"route id each build profile resolves to.",
		Source,
		"Configuration/Route/Value/ProfileRoutes",
	);

	let Allocator = Allocator::default();

	let Builder = AstBuilder::new(&Allocator);

	let Create_Container = {
		let Row_Kind = TSType::new_ts_type_reference(
			SPAN,
			TSTypeName::new_identifier_reference(
				SPAN,
				Allocator.alloc_str("RouteRowKind"),
				&Builder,
			),
			None,
			&Builder,
		);

		let mut Type_Args: OxcVec<'_, TSType<'_>> = OxcVec::new_in(&Builder);

		Type_Args.push(Row_Kind);

		let Type_Arguments =
			TSTypeParameterInstantiation::boxed(SPAN, Type_Args, &Builder);

		let mut Args: OxcVec<'_, Argument<'_>> = OxcVec::new_in(&Builder);

		for Name in ["NoticeID", "Body", "Slots"] {
			Args.push(Argument::from(Expression::new_identifier(
				SPAN,
				Allocator.alloc_str(Name),
				&Builder,
			)));
		}

		Expression::new_call_expression(
			SPAN,
			Expression::new_identifier(
				SPAN,
				Allocator.alloc_str("CreateContainer"),
				&Builder,
			),
			Some(Type_Arguments),
			Args,
			false,
			&Builder,
		)
	};

	let Rows: Vec<Value> = super::super::Profiles::Const
		.iter()
		.map(|(Profile, Preset)| {
			Value::Call {
				Name: String::from("CreateRouteRow"),
				Generic: Vec::new(),
				Args: vec![
					Value::String(format!("ProfileRoute:{Profile}")),
					Value::InlineObject(vec![
						(
							String::from("Profile"),
							Value::String((*Profile).to_string()),
						),
						(
							String::from("RouteID"),
							Value::String(
								Routes::Representative_Of::Fn(*Preset).to_string(),
							),
						),
					]),
					Context_Slot::Value(*Profile, "ProfileRoute", ""),
				],
			}
		})
		.collect();

	let Mapper = Value::Arrow {
		Params: vec![Arrow_Param {
			Name: String::from("Row"),
			Type: None,
			Optional: false,
		}],

		Return_Type: Some(Type::Tuple(vec![
			Type::Named(String::from("string")),
			Type::Named(String::from("RouteRow")),
		])),

		Body: Box::new(Value::InlineArray(vec![
			Value::Member {
				Object: Box::new(Value::Member {
					Object: Box::new(Value::Reference(String::from("Row"))),
					Property: String::from("Body"),
				}),
				Property: String::from("Profile"),
			},
			Value::Reference(String::from("Row")),
		])),
	};

	let Map = Value::Member_Call {
		Object: Box::new(Value::Reference(String::from("Object"))),
		Property: String::from("fromEntries"),
		Generic: Vec::new(),
		Args: vec![Value::Member_Call {
			Object: Box::new(Value::Reference(String::from("ProfileRouteRows"))),
			Property: String::from("map"),
			Generic: Vec::new(),
			Args: vec![Mapper],
		}],
	};

	let Origin = Value::InlineObject(vec![
		(String::from("Certificate"), Value::String(String::new())),
		(
			String::from("Generator"),
			Value::String(String::from("Maintain Codegen Route")),
		),
		(String::from("Source"), Value::String(Source.to_string())),
		(String::from("UpstreamDigest"), Value::String(String::new())),
		(String::from("UpstreamVersion"), Value::String(String::new())),
	]);

	let Sections = vec![
		Section::Text(&Header_Text),
		Section::Import_Specifiers(
			"@codeeditorland/common/Target/Function/Container.js",
			false,
			&[
				("CreateContainer", None, false),
				("Container", None, true),
				("ContainerSlots", None, true),
				("Kind", None, true),
				("NoFacets", None, true),
				("NoticeID", None, true),
			],
		),
		Section::Interface_Typed(
			"RouteRowBody",
			true,
			&[],
			vec![
				Section::Property(
					"Profile",
					Type::Named(String::from("string")),
					false,
					true,
					None,
				),
				Section::Property(
					"RouteID",
					Type::Named(String::from("string")),
					false,
					true,
					None,
				),
			],
			Some("/** Typed body of one profile route row: the flat wire key `Profile` stays verbatim. */"),
			Vec::new(),
		),
		Section::Interface_Typed(
			"RouteRowKind",
			true,
			&["Kind"],
			vec![
				Section::Property(
					"Body",
					Type::Named(String::from("RouteRowBody")),
					false,
					true,
					None,
				),
				Section::Property(
					"Name",
					Type::Literal(String::from("RouteRow")),
					false,
					true,
					None,
				),
				Section::Property(
					"Facets",
					Type::Named(String::from("NoFacets")),
					false,
					true,
					None,
				),
			],
			None,
			Vec::new(),
		),
		Section::Type_Alias(
			"RouteRow",
			true,
			Type::Generic(
				String::from("Container"),
				vec![Type::Named(String::from("RouteRowKind"))],
			),
		),
		Section::Arrow(
			"CreateRouteRow",
			true,
			None,
			&[
				Function_Param::New("NoticeID", "NoticeID"),
				Function_Param::New("Body", "RouteRowBody"),
				Function_Param::New_Default(
					"Slots",
					"ContainerSlots<RouteRowKind>",
					Value::InlineObject(Vec::new()),
				),
			],
			Some("RouteRow"),
			ArrowFunctionBody::from(Create_Container),
			&Allocator,
		),
		Section::Const(
			"RouteOrigin",
			false,
			None,
			None,
			Value::AsConst(Box::new(Origin)),
		),
		Section::Const(
			"ProfileRouteRows",
			true,
			Some("/** Canonical profile route rows: `ProfileRoute:<Profile>` mapped to its representative route id. */"),
			Some("readonly RouteRow[]"),
			Value::Array_Inline(Rows),
		),
		Section::Const(
			"ProfileRoutes",
			true,
			Some("/** Flat wire keys (profile names) mapped verbatim to canonical rows. */"),
			Some("Readonly<Record<string, RouteRow>>"),
			Map,
		),
		Section::Default_Export(None, Value::Reference(String::from("ProfileRoutes"))),
	];

	Module::Fn(Sections).expect("ProfileRoutes TypeScript module renders")
}

use super::super::Routes;
use super::Support::Text::{Context_Slot, Header};

use Syntactic::TypeScript::{
	Emit::{
		Declaration::Param::Function_Param,
		Module, Section,
	},
	Model::{
		Type::TypeScriptModelEnum as Type,
		Value::{Arrow_Param, ModelValueEnum as Value},
	},
	Oxc::{
		Allocator, SPAN,
		Ast::{
			ast::{
				Argument,
				ArrowFunctionBody,
				Expression,
				TSType,
				TSTypeName,
				TSTypeParameterInstantiation,
			},
			builder::AstBuilder,
		},
		Vec as OxcVec,
	},
};
