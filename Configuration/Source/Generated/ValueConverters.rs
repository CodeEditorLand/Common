//! # ValueConverters: generated upstream wire converters
//!
//! Projected from `Common::Value::Converter::Table` by `Maintain Codegen ValueConverters`;
//! consume through `Common::Generated::ValueConverters`. Do not edit by hand.
//!
//! ## Contract
//!
//! - `{Family}_FromWire(Value:&Value) -> Option<{DTO}>`: reads the extHost
//!   wire shape through the table's wire paths and transforms.
//! - `{Family}_ToWire(From:&{DTO}) -> Value`: writes the extHost wire shape
//!   back through the inverse transforms.
//!
//! ## Limits
//!
//! - Converts field shapes and numeric bases only; semantic validation stays
//!   with the DTO and consumer owners.

/// Read a dotted JSON path.
fn Read_Value<'a>(Value:&'a Value, Path:&str) -> Option<&'a Value> {
	let mut Current = Value;

	for Segment in Path.split('.') {
		Current = Current.get(Segment)?;
	}

	Some(Current)
}

/// Read a required unsigned integer.
fn Read_Number(Value:&Value, Path:&str) -> Option<u64> {
	Read_Value(Value, Path)?.as_u64()
}

/// Read a required string.
fn Read_Text<'a>(Value:&'a Value, Path:&str) -> Option<&'a str> {
	Read_Value(Value, Path)?.as_str()
}

/// Read a required boolean.
fn Read_Boolean(Value:&Value, Path:&str) -> Option<bool> {
	Read_Value(Value, Path)?.as_bool()
}

/// Read an optional non-null JSON value.
fn Read_Optional_Value(Value:&Value, Path:&str) -> Option<Value> {
	Read_Value(Value, Path).filter(|Each| !Each.is_null()).cloned()
}

/// Read an optional string.
fn Read_Optional_Text(Value:&Value, Path:&str) -> Option<String> {
	Read_Value(Value, Path).and_then(Value::as_str).map(str::to_string)
}

/// Read an optional boolean.
fn Read_Optional_Boolean(Value:&Value, Path:&str) -> Option<bool> {
	Read_Value(Value, Path).and_then(Value::as_bool)
}

/// Read an optional unsigned integer.
fn Read_Optional_Number(Value:&Value, Path:&str) -> Option<u64> {
	Read_Value(Value, Path).and_then(Value::as_u64)
}

/// Map the upstream `DiagnosticSeverity` to the `IMarkerData` severity.
fn Severity_ToMarker(From:u32) -> Option<u32> {
	match From {
		0 => Some(8),
		1 => Some(4),
		2 => Some(2),
		3 => Some(1),
		_ => None,
	}
}

/// Map the `IMarkerData` severity back to the upstream `DiagnosticSeverity`.
fn Severity_FromMarker(From:u32) -> u32 {
	match From {
		8 => 0,
		4 => 1,
		2 => 2,
		1 => 3,
		_ => From,
	}
}

/// Read a URI string or `URIComponents` object into a URL.
fn URL_FromWire(Value:&Value) -> Option<Url> {
	let Text = match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) = Object.get("external").and_then(Value::as_str) {
				External.to_string()
			} else if let Some(Inner) = Object.get("value").and_then(Value::as_str) {
				Inner.to_string()
			} else {
				let Authority = Object.get("authority").and_then(Value::as_str).unwrap_or("");
				let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");
				let Query = Object.get("query").and_then(Value::as_str).unwrap_or("");
				let Fragment = Object.get("fragment").and_then(Value::as_str).unwrap_or("");
				let Scheme = Object.get("scheme").and_then(Value::as_str).unwrap_or("file");
				Hosted::URL::Build::Fn(Scheme, Authority, Path, Query, Fragment)
			}
		},

		_ => return None,
	};

	Url::parse(&Text).ok()
}

/// Convert one extHost `Position` wire value into `crate::LanguageFeature::DTO::Position::Struct`.
pub fn Position_FromWire(Value:&Value) -> Option<crate::LanguageFeature::DTO::Position::Struct> {
	Some(crate::LanguageFeature::DTO::Position::Struct {
		LineNumber:u32::try_from(Read_Number(Value, "lineNumber")?.saturating_add_signed(-1i64)).ok()?,
		Column:u32::try_from(Read_Number(Value, "column")?.saturating_add_signed(-1i64)).ok()?,
	})
}

/// Convert one `crate::LanguageFeature::DTO::Position::Struct` DTO into the extHost `Position` wire value.
pub fn Position_ToWire(From:&crate::LanguageFeature::DTO::Position::Struct) -> Value {
	let mut Out = Map::new();

	Out.insert("lineNumber".to_string(), Value::from(From.LineNumber.saturating_add_signed(1i32)));

	Out.insert("column".to_string(), Value::from(From.Column.saturating_add_signed(1i32)));

	Value::Object(Out)
}

/// Convert one extHost `Range` wire value into `crate::LanguageFeature::DTO::Range::Struct`.
pub fn Range_FromWire(Value:&Value) -> Option<crate::LanguageFeature::DTO::Range::Struct> {
	Some(crate::LanguageFeature::DTO::Range::Struct {
		StartLineNumber:u32::try_from(Read_Number(Value, "startLineNumber")?.saturating_add_signed(-1i64)).ok()?,
		StartColumn:u32::try_from(Read_Number(Value, "startColumn")?.saturating_add_signed(-1i64)).ok()?,
		EndLineNumber:u32::try_from(Read_Number(Value, "endLineNumber")?.saturating_add_signed(-1i64)).ok()?,
		EndColumn:u32::try_from(Read_Number(Value, "endColumn")?.saturating_add_signed(-1i64)).ok()?,
	})
}

/// Convert one `crate::LanguageFeature::DTO::Range::Struct` DTO into the extHost `Range` wire value.
pub fn Range_ToWire(From:&crate::LanguageFeature::DTO::Range::Struct) -> Value {
	let mut Out = Map::new();

	Out.insert("startLineNumber".to_string(), Value::from(From.StartLineNumber.saturating_add_signed(1i32)));

	Out.insert("startColumn".to_string(), Value::from(From.StartColumn.saturating_add_signed(1i32)));

	Out.insert("endLineNumber".to_string(), Value::from(From.EndLineNumber.saturating_add_signed(1i32)));

	Out.insert("endColumn".to_string(), Value::from(From.EndColumn.saturating_add_signed(1i32)));

	Value::Object(Out)
}

/// Convert one extHost `Location` wire value into `crate::LanguageFeature::DTO::Location::Struct`.
pub fn Location_FromWire(Value:&Value) -> Option<crate::LanguageFeature::DTO::Location::Struct> {
	Some(crate::LanguageFeature::DTO::Location::Struct {
		URI:URL_FromWire(Read_Value(Value, "uri")?)?,
		Range:Range_FromWire(Read_Value(Value, "range")?)?,
	})
}

/// Convert one `crate::LanguageFeature::DTO::Location::Struct` DTO into the extHost `Location` wire value.
pub fn Location_ToWire(From:&crate::LanguageFeature::DTO::Location::Struct) -> Value {
	let mut Out = Map::new();

	Out.insert("uri".to_string(), Value::String(From.URI.to_string()));

	Out.insert("range".to_string(), Range_ToWire(&From.Range));

	Value::Object(Out)
}

/// Convert one extHost `TextEdit` wire value into `crate::LanguageFeature::DTO::TextEdit::Struct`.
pub fn TextEdit_FromWire(Value:&Value) -> Option<crate::LanguageFeature::DTO::TextEdit::Struct> {
	Some(crate::LanguageFeature::DTO::TextEdit::Struct {
		Range:Range_FromWire(Read_Value(Value, "range")?)?,
		NewText:Read_Text(Value, "newText")?.to_string(),
	})
}

/// Convert one `crate::LanguageFeature::DTO::TextEdit::Struct` DTO into the extHost `TextEdit` wire value.
pub fn TextEdit_ToWire(From:&crate::LanguageFeature::DTO::TextEdit::Struct) -> Value {
	let mut Out = Map::new();

	Out.insert("range".to_string(), Range_ToWire(&From.Range));

	Out.insert("newText".to_string(), Value::String(From.NewText.clone()));

	Value::Object(Out)
}

/// Convert one extHost `Diagnostic` wire value into `crate::Diagnostic::DTO::MarkerData::Struct`.
pub fn Diagnostic_FromWire(Value:&Value) -> Option<crate::Diagnostic::DTO::MarkerData::Struct> {
	Some(crate::Diagnostic::DTO::MarkerData::Struct {
		StartLineNumber:u32::try_from(Read_Number(Value, "startLineNumber")?.saturating_add_signed(0i64)).ok()?,
		StartColumn:u32::try_from(Read_Number(Value, "startColumn")?.saturating_add_signed(0i64)).ok()?,
		EndLineNumber:u32::try_from(Read_Number(Value, "endLineNumber")?.saturating_add_signed(0i64)).ok()?,
		EndColumn:u32::try_from(Read_Number(Value, "endColumn")?.saturating_add_signed(0i64)).ok()?,
		Message:Read_Text(Value, "message")?.to_string(),
		Severity:u32::try_from(Read_Number(Value, "severity")?.saturating_add_signed(0i64)).ok()?,
		Source:Read_Optional_Text(Value, "source"),
		Code:Read_Optional_Value(Value, "code"),
		Tags:Read_Optional_Value(Value, "tags").and_then(|Each| serde_json::from_value(Each).ok()),
		RelatedInformation:Read_Optional_Value(Value, "relatedInformation"),
		ModelVersionID:None,
		Origin:None,
	})
}

/// Convert one `crate::Diagnostic::DTO::MarkerData::Struct` DTO into the extHost `Diagnostic` wire value.
pub fn Diagnostic_ToWire(From:&crate::Diagnostic::DTO::MarkerData::Struct) -> Value {
	let mut Out = Map::new();

	Out.insert("startLineNumber".to_string(), Value::from(From.StartLineNumber.saturating_add_signed(0i32)));

	Out.insert("startColumn".to_string(), Value::from(From.StartColumn.saturating_add_signed(0i32)));

	Out.insert("endLineNumber".to_string(), Value::from(From.EndLineNumber.saturating_add_signed(0i32)));

	Out.insert("endColumn".to_string(), Value::from(From.EndColumn.saturating_add_signed(0i32)));

	Out.insert("message".to_string(), Value::String(From.Message.clone()));

	Out.insert("severity".to_string(), Value::from(From.Severity.saturating_add_signed(0i32)));

	if let Some(Each) = &From.Source { Out.insert("source".to_string(), Value::String(Each.clone())); }

	if let Some(Each) = &From.Code { Out.insert("code".to_string(), Each.clone()); }

	if let Some(Each) = &From.Tags { Out.insert("tags".to_string(), serde_json::to_value(Each).unwrap_or(Value::Null)); }

	if let Some(Each) = &From.RelatedInformation { Out.insert("relatedInformation".to_string(), Each.clone()); }

	Value::Object(Out)
}

/// Convert one extHost `MarkdownString` wire value into `crate::LanguageFeature::DTO::MarkdownString::Struct`.
pub fn MarkdownString_FromWire(Value:&Value) -> Option<crate::LanguageFeature::DTO::MarkdownString::Struct> {
	Some(crate::LanguageFeature::DTO::MarkdownString::Struct {
		Value:Read_Text(Value, "value")?.to_string(),
		IsTrusted:Read_Optional_Boolean(Value, "isTrusted"),
		SupportThemeIcons:Read_Optional_Boolean(Value, "supportThemeIcons"),
		SupportHTML:Read_Optional_Boolean(Value, "supportHtml"),
		BaseURI:Read_Optional_Value(Value, "baseUri"),
		URIs:None,
	})
}

/// Convert one `crate::LanguageFeature::DTO::MarkdownString::Struct` DTO into the extHost `MarkdownString` wire value.
pub fn MarkdownString_ToWire(From:&crate::LanguageFeature::DTO::MarkdownString::Struct) -> Value {
	let mut Out = Map::new();

	Out.insert("value".to_string(), Value::String(From.Value.clone()));

	if let Some(Each) = &From.IsTrusted { Out.insert("isTrusted".to_string(), Value::Bool(*Each)); }

	if let Some(Each) = &From.SupportThemeIcons { Out.insert("supportThemeIcons".to_string(), Value::Bool(*Each)); }

	if let Some(Each) = &From.SupportHTML { Out.insert("supportHtml".to_string(), Value::Bool(*Each)); }

	if let Some(Each) = &From.BaseURI { Out.insert("baseUri".to_string(), Each.clone()); }

	Value::Object(Out)
}

/// Convert one extHost `NotebookRange` wire value into `crate::Notebook::DTO::Document::NotebookRange::Struct`.
pub fn NotebookRange_FromWire(Value:&Value) -> Option<crate::Notebook::DTO::Document::NotebookRange::Struct> {
	Some(crate::Notebook::DTO::Document::NotebookRange::Struct {
		Start:u32::try_from(Read_Number(Value, "start")?.saturating_add_signed(0i64)).ok()?,
		End:u32::try_from(Read_Number(Value, "end")?.saturating_add_signed(0i64)).ok()?,
	})
}

/// Convert one `crate::Notebook::DTO::Document::NotebookRange::Struct` DTO into the extHost `NotebookRange` wire value.
pub fn NotebookRange_ToWire(From:&crate::Notebook::DTO::Document::NotebookRange::Struct) -> Value {
	let mut Out = Map::new();

	Out.insert("start".to_string(), Value::from(From.Start.saturating_add_signed(0i32)));

	Out.insert("end".to_string(), Value::from(From.End.saturating_add_signed(0i32)));

	Value::Object(Out)
}

/// Convert one extHost `DebugThread` wire value into `crate::Debug::DTO::Inspect::DebugThread::Struct`.
pub fn DebugThread_FromWire(Value:&Value) -> Option<crate::Debug::DTO::Inspect::DebugThread::Struct> {
	Some(crate::Debug::DTO::Inspect::DebugThread::Struct {
		ID:u32::try_from(Read_Number(Value, "id")?.saturating_add_signed(0i64)).ok()?,
		Name:Read_Text(Value, "name")?.to_string(),
	})
}

/// Convert one `crate::Debug::DTO::Inspect::DebugThread::Struct` DTO into the extHost `DebugThread` wire value.
pub fn DebugThread_ToWire(From:&crate::Debug::DTO::Inspect::DebugThread::Struct) -> Value {
	let mut Out = Map::new();

	Out.insert("id".to_string(), Value::from(From.ID.saturating_add_signed(0i32)));

	Out.insert("name".to_string(), Value::String(From.Name.clone()));

	Value::Object(Out)
}

/// Convert one extHost `DebugStackFrame` wire value into `crate::Debug::DTO::Inspect::DebugStackFrame::Struct`.
pub fn DebugStackFrame_FromWire(Value:&Value) -> Option<crate::Debug::DTO::Inspect::DebugStackFrame::Struct> {
	Some(crate::Debug::DTO::Inspect::DebugStackFrame::Struct {
		ID:u32::try_from(Read_Number(Value, "id")?.saturating_add_signed(0i64)).ok()?,
		Name:Read_Text(Value, "name")?.to_string(),
		SourceURI:Read_Optional_Text(Value, "sourceUri"),
		Line:u32::try_from(Read_Number(Value, "line")?.saturating_add_signed(0i64)).ok()?,
		Column:u32::try_from(Read_Number(Value, "column")?.saturating_add_signed(0i64)).ok()?,
		ThreadID:0,
	})
}

/// Convert one `crate::Debug::DTO::Inspect::DebugStackFrame::Struct` DTO into the extHost `DebugStackFrame` wire value.
pub fn DebugStackFrame_ToWire(From:&crate::Debug::DTO::Inspect::DebugStackFrame::Struct) -> Value {
	let mut Out = Map::new();

	Out.insert("id".to_string(), Value::from(From.ID.saturating_add_signed(0i32)));

	Out.insert("name".to_string(), Value::String(From.Name.clone()));

	if let Some(Each) = &From.SourceURI { Out.insert("sourceUri".to_string(), Value::String(Each.clone())); }

	Out.insert("line".to_string(), Value::from(From.Line.saturating_add_signed(0i32)));

	Out.insert("column".to_string(), Value::from(From.Column.saturating_add_signed(0i32)));

	Value::Object(Out)
}

/// Number of generated wire converter families.
pub const Count:usize = 9;

#[cfg(test)]
mod Test {
	#[test]
	fn PositionRoundTrips() {
		let Wire = json!({"lineNumber": 2, "column": 3});

		let DTO = super::Position_FromWire(&Wire).expect("position");

		assert_eq!(DTO.LineNumber, 1);

		assert_eq!(DTO.Column, 2);

		assert_eq!(super::Position_ToWire(&DTO), Wire);
	}

	#[test]
	fn RangeRoundTrips() {
		let Wire = json!({"startLineNumber": 1, "startColumn": 1, "endLineNumber": 4, "endColumn": 2});

		let DTO = super::Range_FromWire(&Wire).expect("range");

		assert_eq!(DTO.EndLineNumber, 3);

		assert_eq!(super::Range_ToWire(&DTO), Wire);
	}

	#[test]
	fn DiagnosticRoundTrips() {
		let Wire = json!({"startLineNumber": 2, "startColumn": 3, "endLineNumber": 2, "endColumn": 5, "message": "m", "severity": 4, "source": "s", "tags": [1, 2]});

		let DTO = super::Diagnostic_FromWire(&Wire).expect("diagnostic");

		assert_eq!(DTO.Severity, 4);

		assert_eq!(DTO.Tags, Some(vec![1, 2]));

		assert_eq!(super::Diagnostic_ToWire(&DTO), Wire);
	}

	#[test]
	fn LocationTextEditMarkdownNotebookAndDebugRoundTrip() {
		let Location = super::Location_FromWire(&json!({"uri": "file:///a", "range": {"startLineNumber": 1, "startColumn": 1, "endLineNumber": 1, "endColumn": 2}})).expect("location");

		assert_eq!(super::Location_ToWire(&Location), json!({"uri": "file:///a", "range": {"startLineNumber": 1, "startColumn": 1, "endLineNumber": 1, "endColumn": 2}}));

		let Edit = super::TextEdit_FromWire(&json!({"range": {"startLineNumber": 1, "startColumn": 1, "endLineNumber": 1, "endColumn": 2}, "newText": "x"})).expect("edit");

		assert_eq!(Edit.NewText, "x");

		let Markdown = super::MarkdownString_FromWire(&json!({"value": "v", "isTrusted": true, "supportHtml": true})).expect("markdown");

		assert_eq!(Markdown.Value, "v");

		assert_eq!(Markdown.IsTrusted, Some(true));

		let Notebook = super::NotebookRange_FromWire(&json!({"start": 1, "end": 3})).expect("notebook");

		assert_eq!(Notebook.End, 3);

		let Thread = super::DebugThread_FromWire(&json!({"id": 7, "name": "main"})).expect("thread");

		assert_eq!(Thread.ID, 7);

		let Frame = super::DebugStackFrame_FromWire(&json!({"id": 8, "name": "f", "sourceUri": "file:///a", "line": 2, "column": 3})).expect("frame");

		assert_eq!(Frame.ThreadID, 0);

		assert_eq!(Frame.SourceURI.as_deref(), Some("file:///a"));
	}

	use serde_json::json;
}

use serde_json::{Map, Value};

use url::Url;
