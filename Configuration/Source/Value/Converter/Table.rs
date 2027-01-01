//! # Common::Value::Converter::Table: the authored value-type rows
//!
//! ## Contract
//!
//! - `Rows`: the closed ordered list of value-type converter families; the
//!   generator renders one Rust and/or TypeScript converter pair per row.
//! - `MUST` keep every upstream path a real member of the pinned upstream
//!   source and every DTO field a real field of the named DTO contract
//!   (mechanism: `Maintain Codegen ValueConverters` validation).
//!
//! ## Limits
//!
//! - `WorkspaceEdit` and `CallHierarchyItem` have no Land DTO contract yet and
//!   therefore have no row here; see the task report for the follow-up.

/// Every authored value-type converter family, in family order.
pub const Rows: &[Row::ConverterRowRow] = &[
	Row::ConverterRowRow {
		Family: "Position",

		Upstream: "Position",

		Source: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/position.ts",

		DTO_Type: "Common::LanguageFeature::DTO::Position::DTOPosition",

		DTO_Family: "LanguageFeature",

		DTO_Key: "Span::Position::DTOPosition",

		Rust: true,

		Fields: &[
			Field {
				Upstream: "line",

				Wire: "lineNumber",

				DTO: "LineNumber",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::SubtractOne,
			},
			Field {
				Upstream: "character",

				Wire: "column",

				DTO: "Column",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::SubtractOne,
			},
		],

		Defaults: &[],
	},
	Row::ConverterRowRow {
		Family: "Range",

		Upstream: "Range",

		Source: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/range.ts",

		DTO_Type: "Common::LanguageFeature::DTO::Range::DTORange",

		DTO_Family: "LanguageFeature",

		DTO_Key: "Span::Range::DTORange",

		Rust: true,

		Fields: &[
			Field {
				Upstream: "start.line",

				Wire: "startLineNumber",

				DTO: "StartLineNumber",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::SubtractOne,
			},
			Field {
				Upstream: "start.character",

				Wire: "startColumn",

				DTO: "StartColumn",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::SubtractOne,
			},
			Field {
				Upstream: "end.line",

				Wire: "endLineNumber",

				DTO: "EndLineNumber",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::SubtractOne,
			},
			Field {
				Upstream: "end.character",

				Wire: "endColumn",

				DTO: "EndColumn",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::SubtractOne,
			},
		],

		Defaults: &[],
	},
	Row::ConverterRowRow {
		Family: "Selection",

		Upstream: "Selection",

		Source: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/selection.ts",

		DTO_Type: "SelectionWire",

		DTO_Family: "",

		DTO_Key: "",

		Rust: false,

		Fields: &[
			Field {
				Upstream: "anchor.line",

				Wire: "selectionStartLineNumber",

				DTO: "selectionStartLineNumber",

				Kind: Kind::Number,

				Transform: Transform::AddOne,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "anchor.character",

				Wire: "selectionStartColumn",

				DTO: "selectionStartColumn",

				Kind: Kind::Number,

				Transform: Transform::AddOne,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "active.line",

				Wire: "positionLineNumber",

				DTO: "positionLineNumber",

				Kind: Kind::Number,

				Transform: Transform::AddOne,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "active.character",

				Wire: "positionColumn",

				DTO: "positionColumn",

				Kind: Kind::Number,

				Transform: Transform::AddOne,

				Wire_Transform: Transform::Identity,
			},
		],

		Defaults: &[],
	},
	Row::ConverterRowRow {
		Family: "Location",

		Upstream: "Location",

		Source: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/location.ts",

		DTO_Type: "Common::LanguageFeature::DTO::Location::DTOLocation",

		DTO_Family: "LanguageFeature",

		DTO_Key: "Span::Location::DTOLocation",

		Rust: true,

		Fields: &[
			Field {
				Upstream: "uri",

				Wire: "uri",

				DTO: "URI",

				Kind: Kind::Url,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "range",

				Wire: "range",

				DTO: "Range",

				Kind: Kind::Range,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
		],

		Defaults: &[],
	},
	Row::ConverterRowRow {
		Family: "TextEdit",

		Upstream: "TextEdit",

		Source: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/textEdit.ts",

		DTO_Type: "Common::LanguageFeature::DTO::TextEdit::DTOTextEdit",

		DTO_Family: "LanguageFeature",

		DTO_Key: "Span::TextEdit::DTOTextEdit",

		Rust: true,

		Fields: &[
			Field {
				Upstream: "range",

				Wire: "range",

				DTO: "Range",

				Kind: Kind::Range,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "newText",

				Wire: "newText",

				DTO: "NewText",

				Kind: Kind::Text,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
		],

		Defaults: &[],
	},
	Row::ConverterRowRow {
		Family: "Diagnostic",

		Upstream: "Diagnostic",

		Source: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/diagnostic.ts",

		DTO_Type: "Common::Diagnostic::DTO::MarkerData::DTOMarkerData",

		DTO_Family: "Diagnostic",

		DTO_Key: "MarkerData::DTOMarkerData",

		Rust: true,

		Fields: &[
			Field {
				Upstream: "range.start.line",

				Wire: "startLineNumber",

				DTO: "StartLineNumber",

				Kind: Kind::Number,

				Transform: Transform::AddOne,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "range.start.character",

				Wire: "startColumn",

				DTO: "StartColumn",

				Kind: Kind::Number,

				Transform: Transform::AddOne,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "range.end.line",

				Wire: "endLineNumber",

				DTO: "EndLineNumber",

				Kind: Kind::Number,

				Transform: Transform::AddOne,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "range.end.character",

				Wire: "endColumn",

				DTO: "EndColumn",

				Kind: Kind::Number,

				Transform: Transform::AddOne,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "message",

				Wire: "message",

				DTO: "Message",

				Kind: Kind::Text,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "severity",

				Wire: "severity",

				DTO: "Severity",

				Kind: Kind::Number,

				Transform: Transform::Severity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "source",

				Wire: "source",

				DTO: "Source",

				Kind: Kind::OptionalText,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "code",

				Wire: "code",

				DTO: "Code",

				Kind: Kind::OptionalOpaque,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "tags",

				Wire: "tags",

				DTO: "Tags",

				Kind: Kind::OptionalNumberList,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "relatedInformation",

				Wire: "relatedInformation",

				DTO: "RelatedInformation",

				Kind: Kind::OptionalOpaque,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
		],

		Defaults: &[
			("ModelVersionID", "modelVersionId", "None"),
			("Origin", "origin", "None"),
		],
	},
	Row::ConverterRowRow {
		Family: "MarkdownString",

		Upstream: "MarkdownString",

		Source: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/markdownString.ts",

		DTO_Type: "Common::LanguageFeature::DTO::MarkdownString::DTOMarkdownString",

		DTO_Family: "LanguageFeature",

		DTO_Key: "Span::MarkdownString::DTOMarkdownString",

		Rust: true,

		Fields: &[
			Field {
				Upstream: "value",

				Wire: "value",

				DTO: "Value",

				Kind: Kind::Text,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "isTrusted",

				Wire: "isTrusted",

				DTO: "IsTrusted",

				Kind: Kind::OptionalBoolean,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "supportThemeIcons",

				Wire: "supportThemeIcons",

				DTO: "SupportThemeIcons",

				Kind: Kind::OptionalBoolean,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "supportHtml",

				Wire: "supportHtml",

				DTO: "SupportHTML",

				Kind: Kind::OptionalBoolean,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "baseUri",

				Wire: "baseUri",

				DTO: "BaseURI",

				Kind: Kind::OptionalOpaque,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
		],

		Defaults: &[("URIs", "uris", "None")],
	},
	Row::ConverterRowRow {
		Family: "NotebookRange",

		Upstream: "NotebookRange",

		Source: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/notebooks.ts",

		DTO_Type: "Common::Notebook::DTO::Document::NotebookRange::DocumentNotebookRange",

		DTO_Family: "Notebook",

		DTO_Key: "Document::NotebookRange::DocumentNotebookRange",

		Rust: true,

		Fields: &[
			Field {
				Upstream: "start",

				Wire: "start",

				DTO: "Start",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "end",

				Wire: "end",

				DTO: "End",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
		],

		Defaults: &[],
	},
	Row::ConverterRowRow {
		Family: "DebugThread",

		Upstream: "Thread",

		Source: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/debug/common/debugProtocol.d.ts",

		DTO_Type: "Common::Debug::DTO::Inspect::DebugThread::InspectDebugThread",

		DTO_Family: "Debug",

		DTO_Key: "Inspect::DebugThread::InspectDebugThread",

		Rust: true,

		Fields: &[
			Field {
				Upstream: "id",

				Wire: "id",

				DTO: "ID",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "name",

				Wire: "name",

				DTO: "Name",

				Kind: Kind::Text,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
		],

		Defaults: &[],
	},
	Row::ConverterRowRow {
		Family: "DebugStackFrame",

		Upstream: "StackFrame",

		Source: "Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/debug/common/debugProtocol.d.ts",

		DTO_Type: "Common::Debug::DTO::Inspect::DebugStackFrame::InspectDebugStackFrame",

		DTO_Family: "Debug",

		DTO_Key: "Inspect::DebugStackFrame::InspectDebugStackFrame",

		Rust: true,

		Fields: &[
			Field {
				Upstream: "id",

				Wire: "id",

				DTO: "ID",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "name",

				Wire: "name",

				DTO: "Name",

				Kind: Kind::Text,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "source.path",

				Wire: "sourceUri",

				DTO: "SourceURI",

				Kind: Kind::OptionalText,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "line",

				Wire: "line",

				DTO: "Line",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
			Field {
				Upstream: "column",

				Wire: "column",

				DTO: "Column",

				Kind: Kind::Number,

				Transform: Transform::Identity,

				Wire_Transform: Transform::Identity,
			},
		],

		Defaults: &[("ThreadID", "threadId", "0")],
	},
];

use super::{
	Field::ConverterFieldRow as Field,
	Kind::ConverterKindEnum as Kind,
	Row,
	Transform::ConverterTransform as Transform,
};
