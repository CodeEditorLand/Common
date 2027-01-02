//! # Common::ErrorTaxonomy::Render::TypeScriptMessageCatalog: generated TypeScript message-catalog helpers appended to the checked-in `ErrorTaxonomy.ts` projection

/// Generated TypeScript message-catalog sections appended to the checked-in
/// `ErrorTaxonomy.ts` projection: the canonical `MessageFieldDescriptor`,
/// `MessageTelemetryProjection`, `MessageLogProjection` and
/// `MessageCatalogRow` interface family plus the typed builder arrow consts and
/// catalog formatter functions, each emitted as a typed
/// `Syntactic::TypeScript::Emit` section.
pub(crate) fn Fn() -> Vec<ModuleSection> {
	let Allocator = Allocator::default();

	let mut Sections: Vec<ModuleSection> = Vec::new();

	Sections.push(Section::Type_Alias(
		"MessageFieldKind",
		true,
		Type::Union(vec![
			Type::Literal(String::from("string")),
			Type::Literal(String::from("integer")),
			Type::Literal(String::from("boolean")),
		]),
	));

	Sections.push(Section::Type_Alias_Typed(
		"ErrorFieldKind",
		true,
		Named("MessageFieldKind"),
		Some("/** Compatibility alias: error field kinds are the one canonical MessageFieldKind union. */"),
		Vec::new(),
	));

	Sections.push(Section::Interface_Typed(
		"MessageFieldDescriptorBody",
		true,
		&[],
		vec![
			Property("Name", Named("string"), false),
			Property("Kind", Named("MessageFieldKind"), false),
			Property("Required", Named("boolean"), false),
		],
		Some("/** Typed body of one message field descriptor Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Interface_Typed(
		"MessageFieldDescriptorKind",
		true,
		&["Kind"],
		vec![
			Property("Body", Named("MessageFieldDescriptorBody"), false),
			Property("Name", Type::Literal(String::from("MessageFieldDescriptor")), false),
			Property("Facets", Named("NoFacets"), false),
		],
		Some("/** Kind schema of one message field descriptor Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Type_Alias_Typed(
		"MessageFieldDescriptor",
		true,
		Type::Generic(String::from("Container"), vec![Named("MessageFieldDescriptorKind")]),
		Some("/** One declared message template field as a canonical Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Type_Alias_Typed(
		"ErrorCatalogFieldDescriptor",
		true,
		Named("MessageFieldDescriptor"),
		Some("/** Compatibility alias: error field descriptors are the one canonical MessageFieldDescriptor row. */"),
		Vec::new(),
	));

	Sections.push(Section::Interface_Typed(
		"MessageTelemetryProjectionBody",
		true,
		&[],
		vec![
			Property("Event", Named("string"), false),
			Property("Tag", Named("string"), false),
			Property("TagProperty", Type::Literal(String::from("error_tag")), false),
			Property("MessageProperty", Type::Literal(String::from("error_message")), false),
		],
		Some("/** Typed body of one message telemetry projection Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Interface_Typed(
		"MessageTelemetryProjectionKind",
		true,
		&["Kind"],
		vec![
			Property("Body", Named("MessageTelemetryProjectionBody"), false),
			Property("Name", Type::Literal(String::from("MessageTelemetryProjection")), false),
			Property("Facets", Named("NoFacets"), false),
		],
		Some("/** Kind schema of one message telemetry projection Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Type_Alias_Typed(
		"MessageTelemetryProjection",
		true,
		Type::Generic(String::from("Container"), vec![Named("MessageTelemetryProjectionKind")]),
		Some("/** One message telemetry projection as a canonical Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Interface_Typed(
		"MessageLogProjectionBody",
		true,
		&[],
		vec![
			Property("Event", Named("string"), false),
			Property("Level", Named("ErrorSeverity"), false),
			Property("Tag", Named("string"), false),
		],
		Some("/** Typed body of one message log projection Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Interface_Typed(
		"MessageLogProjectionKind",
		true,
		&["Kind"],
		vec![
			Property("Body", Named("MessageLogProjectionBody"), false),
			Property("Name", Type::Literal(String::from("MessageLogProjection")), false),
			Property("Facets", Named("NoFacets"), false),
		],
		Some("/** Kind schema of one message log projection Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Type_Alias_Typed(
		"MessageLogProjection",
		true,
		Type::Generic(String::from("Container"), vec![Named("MessageLogProjectionKind")]),
		Some("/** One message log projection as a canonical Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Interface_Typed(
		"MessageCatalogRowBody",
		true,
		&[],
		vec![
			Property("Code", Named("string"), false),
			Property("Variant", Named("string"), false),
			Property(
				"Family",
				Type::Union(vec![
					Type::Literal(String::from("diagnostic")),
					Type::Literal(String::from("error")),
				]),
				false,
			),
			Property("Severity", Named("ErrorSeverity"), false),
			Property("DefaultTemplate", Named("string"), false),
			Property(
				"Fields",
				Type::ReadonlyArray(Box::new(Named("MessageFieldDescriptor"))),
				false,
			),
			Property("NLSKey", Named("string"), false),
			Property("Telemetry", Named("MessageTelemetryProjection"), false),
			Property("Log", Named("MessageLogProjection"), false),
		],
		Some("/** Typed body of one message catalog row Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Interface_Typed(
		"MessageCatalogRowKind",
		true,
		&["Kind"],
		vec![
			Property("Body", Named("MessageCatalogRowBody"), false),
			Property("Name", Type::Literal(String::from("MessageCatalogRow")), false),
			Property("Facets", Named("NoFacets"), false),
		],
		Some("/** Kind schema of one message catalog row Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Type_Alias_Typed(
		"MessageCatalogRow",
		true,
		Type::Generic(String::from("Container"), vec![Named("MessageCatalogRowKind")]),
		Some("/** One generated message catalog row as a canonical Container row. */"),
		Vec::new(),
	));

	Sections.push(Section::Type_Alias_Typed(
		"ErrorCatalogRow",
		true,
		Named("MessageCatalogRow"),
		Some("/** Compatibility alias: an error catalog row is the same canonical MessageCatalogRow with Family \"error\". */"),
		Vec::new(),
	));

	Sections.push(Section::Const(
		"CreateMessageFieldDescriptor",
		true,
		Some("/** Builds one canonical message field descriptor row. */"),
		None,
		Value::Raw(String::from("(Body: MessageFieldDescriptorBody): MessageFieldDescriptor => CreateContainer<MessageFieldDescriptorKind>(`MessageFieldDescriptor:${Body.Name}`, Body)")),
	));

	Sections.push(Section::Const(
		"CreateMessageTelemetryProjection",
		true,
		Some("/** Builds one canonical message telemetry projection row. */"),
		None,
		Value::Raw(String::from("(Body: MessageTelemetryProjectionBody): MessageTelemetryProjection => CreateContainer<MessageTelemetryProjectionKind>(`MessageTelemetryProjection:${Body.Tag}:${Body.Event}`, Body)")),
	));

	Sections.push(Section::Const(
		"CreateMessageLogProjection",
		true,
		Some("/** Builds one canonical message log projection row. */"),
		None,
		Value::Raw(String::from("(Body: MessageLogProjectionBody): MessageLogProjection => CreateContainer<MessageLogProjectionKind>(`MessageLogProjection:${Body.Event}`, Body)")),
	));

	Sections.push(Section::Const(
		"CreateMessageCatalogRow",
		true,
		Some("/** Builds one canonical message catalog row. */"),
		None,
		Value::Raw(String::from("(Body: MessageCatalogRowBody): MessageCatalogRow => CreateContainer<MessageCatalogRowKind>(`MessageCatalogRow:${Body.Family}:${Body.Code}`, Body)")),
	));

	Sections.push(Helper(
		&Allocator,
		"MessageLogTag",
		true,
		&[Function_Param::New("Code", "string")],
		"string",
		"const Parts = Code.split(\".\");\nif (Code.startsWith(\"mountain.\")) return Parts[1] ?? \"mountain\";\nreturn Parts[0] ?? \"error\";",
	));

	Sections.push(Helper(
		&Allocator,
		"TemplateFieldDescriptors",
		true,
		&[Function_Param::New("Template", "string")],
		"readonly ErrorCatalogFieldDescriptor[]",
		"const Names: string[] = [];\nfor (const Match of Template.matchAll(/\\{([A-Za-z0-9_]+)\\}/g)) {\n\tconst Name = Match[1];\n\tif (Name !== undefined && !Names.includes(Name)) Names.push(Name);\n}\nreturn Names.map((Name): ErrorCatalogFieldDescriptor => CreateMessageFieldDescriptor({ Name, Kind: \"string\", Required: true }));",
	));

	Sections.push(Helper(
		&Allocator,
		"BuildErrorMessageCatalog",
		true,
		&[],
		"readonly ErrorCatalogRow[]",
		"return ErrorCodes.map((Code: ErrorCode): ErrorCatalogRow => {\n\tconst Descriptor = ErrorTaxonomy[Code].Body;\n\tconst Event = Descriptor.severity === \"warn\" || Descriptor.severity === \"error\" ? \"land:{tier}:error\" : \"\";\n\treturn CreateMessageCatalogRow({\n\t\tCode: Descriptor.code,\n\t\tVariant: Descriptor.variant,\n\t\tFamily: \"error\",\n\t\tSeverity: Descriptor.severity,\n\t\tDefaultTemplate: Descriptor.messageTemplate,\n\t\tFields: TemplateFieldDescriptors(Descriptor.messageTemplate),\n\t\tNLSKey: `error.${Descriptor.code}`,\n\t\tTelemetry: CreateMessageTelemetryProjection({ Event, Tag: Descriptor.code, TagProperty: \"error_tag\", MessageProperty: \"error_message\" }),\n\t\tLog: CreateMessageLogProjection({ Event: Descriptor.code, Level: Descriptor.severity, Tag: MessageLogTag(Descriptor.code) }),\n\t});\n});",
	));

	Sections.push(Helper(
		&Allocator,
		"RenderDefaultErrorMessage",
		true,
		&[
			Function_Param::New("CodeOrDescriptor", "ErrorCode | ErrorDescriptor"),
			Function_Param::New_Default(
				"Values",
				"Readonly<Record<string, string | number | boolean>>",
				Value::Object(Vec::new()),
			),
		],
		"string",
		"return RenderErrorMessage(CodeOrDescriptor, Values);",
	));

	Sections.push(Helper(
		&Allocator,
		"ErrorNLSKey",
		true,
		&[Function_Param::New("Code", "ErrorCode")],
		"string",
		"return `error.${Code}`;",
	));

	Sections.push(Helper(
		&Allocator,
		"ProjectErrorTelemetry",
		true,
		&[
			Function_Param::New("Code", "ErrorCode"),
			Function_Param::New("Message", "string"),
		],
		"{ readonly event: string; readonly error_tag: string; readonly error_message: string } | undefined",
		"const Descriptor = ErrorTaxonomy[Code].Body;\nif (Descriptor.severity !== \"warn\" && Descriptor.severity !== \"error\") return undefined;\nreturn { event: \"land:{tier}:error\", error_tag: Descriptor.code, error_message: Message };",
	));

	Sections.push(Helper(
		&Allocator,
		"ProjectErrorLog",
		true,
		&[Function_Param::New("Code", "ErrorCode")],
		"MessageLogProjection",
		"const Descriptor = ErrorTaxonomy[Code].Body;\nreturn CreateMessageLogProjection({ Event: Descriptor.code, Level: Descriptor.severity, Tag: MessageLogTag(Descriptor.code) });",
	));

	Sections
}

use super::ErrorTaxonomyEmit::{Helper, Named, Property};

use Syntactic::TypeScript::{
	Emit::{Declaration::Param::Function_Param, Section},
	Model::{
		Module::Section::ModuleSection,
		Type::TypeScriptModelEnum as Type,
		Value::ModelValueEnum as Value,
	},
	Oxc::Allocator,
};