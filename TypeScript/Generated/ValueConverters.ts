/**
 * # ValueConverters: generated upstream VS Code value converters
 *
 * Projected from `Common::Value::Converter::Table` by `Maintain Codegen ValueConverters`.
 * Consume through `@codeeditorland/common/Generated/ValueConverters.js`. Do not edit by hand.
 *
 * ## Contract
 *
 * - `{Family}FromUpstream(Value)` reads a VS Code value (a class instance or
 *   plain object) into the Land DTO wire shape.
 * - `{Family}ToUpstream(Value)` writes the Land DTO wire shape back into the
 *   upstream VS Code value shape.
 *
 * ## Limits
 *
 * - Converts field shapes and numeric bases only; semantic validation stays
 *   with the DTO and consumer owners.
 */

const ReadPath = (Value: any, Path: string): any => {
	let Current = Value;

	for (const Segment of Path.split(".")) {
		if (Current === null || Current === undefined || typeof Current !== "object") {
			return undefined;
		}

		if (Object.prototype.hasOwnProperty.call(Current, Segment)) {
			Current = Current[Segment];
		} else if (Object.prototype.hasOwnProperty.call(Current, `_${Segment}`)) {
			Current = Current[`_${Segment}`];
		} else {
			return undefined;
		}
	}

	return Current;
};

const SetPath = (Target: any, Path: string, Value: any): void => {
	const Segments = Path.split(".");

	let Current = Target;

	for (let Index = 0; Index < Segments.length - 1; Index++) {
		const Segment = Segments[Index]!;

		if (Current[Segment] === null || typeof Current[Segment] !== "object") {
			Current[Segment] = {};
		}

		Current = Current[Segment];
	}

	Current[Segments[Segments.length - 1]!] = Value;
};

const ReadNumber = (Value: any, Path: string): number | undefined => {
	const Raw = ReadPath(Value, Path);

	return typeof Raw === "number" && Number.isFinite(Raw) ? Raw : undefined;
};

const ReadText = (Value: any, Path: string): string | undefined => {
	const Raw = ReadPath(Value, Path);

	return typeof Raw === "string" ? Raw : undefined;
};

const ReadBoolean = (Value: any, Path: string): boolean | undefined => {
	const Raw = ReadPath(Value, Path);

	return typeof Raw === "boolean" ? Raw : undefined;
};

const ReadValue = (Value: any, Path: string): any | undefined => {
	const Raw = ReadPath(Value, Path);

	return Raw === null || Raw === undefined ? undefined : Raw;
};

const ReadURI = (Value: any, Path: string): string | undefined => {
	const Raw = ReadPath(Value, Path);

	if (typeof Raw === "string") return Raw;

	if (Raw !== null && Raw !== undefined && typeof Raw === "object" && typeof Raw.toString === "function" && Raw.toString !== Object.prototype.toString) {
		const Text = Raw.toString();

		return typeof Text === "string" && Text.length > 0 ? Text : undefined;
	}

	return undefined;
};

const SeverityToMarker = (From: number): number | undefined => {
	switch (From) {
		case 0:
			return 8;
		case 1:
			return 4;
		case 2:
			return 2;
		case 3:
			return 1;
		default:
			return undefined;
	}
};

const SeverityFromMarker = (From: number): number => {
	switch (From) {
		case 8:
			return 0;
		case 4:
			return 1;
		case 2:
			return 2;
		case 1:
			return 3;
		default:
			return From;
	}
};

export const PositionFromUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const LineNumber = ReadNumber(Value, "line");

	if (LineNumber === undefined) return undefined;

	Out["lineNumber"] = LineNumber + 0;

	const Column = ReadNumber(Value, "character");

	if (Column === undefined) return undefined;

	Out["column"] = Column + 0;

	return Out;
};

export const PositionToUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Field_LineNumber = ReadNumber(Value, "lineNumber");

	if (Field_LineNumber === undefined) return undefined;

	SetPath(Out, "line", Field_LineNumber + 0);

	const Field_Column = ReadNumber(Value, "column");

	if (Field_Column === undefined) return undefined;

	SetPath(Out, "character", Field_Column + 0);

	return Out;
};

export const RangeFromUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const StartLineNumber = ReadNumber(Value, "start.line");

	if (StartLineNumber === undefined) return undefined;

	Out["startLineNumber"] = StartLineNumber + 0;

	const StartColumn = ReadNumber(Value, "start.character");

	if (StartColumn === undefined) return undefined;

	Out["startColumn"] = StartColumn + 0;

	const EndLineNumber = ReadNumber(Value, "end.line");

	if (EndLineNumber === undefined) return undefined;

	Out["endLineNumber"] = EndLineNumber + 0;

	const EndColumn = ReadNumber(Value, "end.character");

	if (EndColumn === undefined) return undefined;

	Out["endColumn"] = EndColumn + 0;

	return Out;
};

export const RangeToUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Field_StartLineNumber = ReadNumber(Value, "startLineNumber");

	if (Field_StartLineNumber === undefined) return undefined;

	SetPath(Out, "start.line", Field_StartLineNumber + 0);

	const Field_StartColumn = ReadNumber(Value, "startColumn");

	if (Field_StartColumn === undefined) return undefined;

	SetPath(Out, "start.character", Field_StartColumn + 0);

	const Field_EndLineNumber = ReadNumber(Value, "endLineNumber");

	if (Field_EndLineNumber === undefined) return undefined;

	SetPath(Out, "end.line", Field_EndLineNumber + 0);

	const Field_EndColumn = ReadNumber(Value, "endColumn");

	if (Field_EndColumn === undefined) return undefined;

	SetPath(Out, "end.character", Field_EndColumn + 0);

	return Out;
};

export const SelectionFromUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const selectionStartLineNumber = ReadNumber(Value, "anchor.line");

	if (selectionStartLineNumber === undefined) return undefined;

	Out["selectionStartLineNumber"] = selectionStartLineNumber + 1;

	const selectionStartColumn = ReadNumber(Value, "anchor.character");

	if (selectionStartColumn === undefined) return undefined;

	Out["selectionStartColumn"] = selectionStartColumn + 1;

	const positionLineNumber = ReadNumber(Value, "active.line");

	if (positionLineNumber === undefined) return undefined;

	Out["positionLineNumber"] = positionLineNumber + 1;

	const positionColumn = ReadNumber(Value, "active.character");

	if (positionColumn === undefined) return undefined;

	Out["positionColumn"] = positionColumn + 1;

	return Out;
};

export const SelectionToUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Field_selectionStartLineNumber = ReadNumber(Value, "selectionStartLineNumber");

	if (Field_selectionStartLineNumber === undefined) return undefined;

	SetPath(Out, "anchor.line", Field_selectionStartLineNumber + -1);

	const Field_selectionStartColumn = ReadNumber(Value, "selectionStartColumn");

	if (Field_selectionStartColumn === undefined) return undefined;

	SetPath(Out, "anchor.character", Field_selectionStartColumn + -1);

	const Field_positionLineNumber = ReadNumber(Value, "positionLineNumber");

	if (Field_positionLineNumber === undefined) return undefined;

	SetPath(Out, "active.line", Field_positionLineNumber + -1);

	const Field_positionColumn = ReadNumber(Value, "positionColumn");

	if (Field_positionColumn === undefined) return undefined;

	SetPath(Out, "active.character", Field_positionColumn + -1);

	return Out;
};

export const LocationFromUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const URI = ReadURI(Value, "uri");

	if (URI === undefined) return undefined;

	Out["uri"] = URI;

	const Range = RangeFromUpstream(ReadPath(Value, "range"));

	if (Range === undefined) return undefined;

	Out["range"] = Range;

	return Out;
};

export const LocationToUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Field_URI = ReadText(Value, "uri");

	if (Field_URI === undefined) return undefined;

	SetPath(Out, "uri", Field_URI);

	const Field_Range = RangeToUpstream(ReadPath(Value, "range"));

	if (Field_Range === undefined) return undefined;

	SetPath(Out, "range", Field_Range);

	return Out;
};

export const TextEditFromUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Range = RangeFromUpstream(ReadPath(Value, "range"));

	if (Range === undefined) return undefined;

	Out["range"] = Range;

	const NewText = ReadText(Value, "newText");

	if (NewText === undefined) return undefined;

	Out["newText"] = NewText;

	return Out;
};

export const TextEditToUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Field_Range = RangeToUpstream(ReadPath(Value, "range"));

	if (Field_Range === undefined) return undefined;

	SetPath(Out, "range", Field_Range);

	const Field_NewText = ReadText(Value, "newText");

	if (Field_NewText === undefined) return undefined;

	SetPath(Out, "newText", Field_NewText);

	return Out;
};

export const DiagnosticFromUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const StartLineNumber = ReadNumber(Value, "range.start.line");

	if (StartLineNumber === undefined) return undefined;

	Out["startLineNumber"] = StartLineNumber + 1;

	const StartColumn = ReadNumber(Value, "range.start.character");

	if (StartColumn === undefined) return undefined;

	Out["startColumn"] = StartColumn + 1;

	const EndLineNumber = ReadNumber(Value, "range.end.line");

	if (EndLineNumber === undefined) return undefined;

	Out["endLineNumber"] = EndLineNumber + 1;

	const EndColumn = ReadNumber(Value, "range.end.character");

	if (EndColumn === undefined) return undefined;

	Out["endColumn"] = EndColumn + 1;

	const Message = ReadText(Value, "message");

	if (Message === undefined) return undefined;

	Out["message"] = Message;

	const Severity = ReadNumber(Value, "severity");

	if (Severity === undefined) return undefined;

	const Mapped = SeverityToMarker(Severity);

	if (Mapped === undefined) return undefined;

	Out["severity"] = Mapped;

	const Source = ReadText(Value, "source");

	if (Source !== undefined) Out["source"] = Source;

	const Code = ReadValue(Value, "code");

	if (Code !== undefined) Out["code"] = Code;

	const Tags = ReadValue(Value, "tags");

	if (Tags !== undefined) Out["tags"] = Tags;

	const RelatedInformation = ReadValue(Value, "relatedInformation");

	if (RelatedInformation !== undefined) Out["relatedInformation"] = RelatedInformation;

	return Out;
};

export const DiagnosticToUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Field_StartLineNumber = ReadNumber(Value, "startLineNumber");

	if (Field_StartLineNumber === undefined) return undefined;

	SetPath(Out, "range.start.line", Field_StartLineNumber + -1);

	const Field_StartColumn = ReadNumber(Value, "startColumn");

	if (Field_StartColumn === undefined) return undefined;

	SetPath(Out, "range.start.character", Field_StartColumn + -1);

	const Field_EndLineNumber = ReadNumber(Value, "endLineNumber");

	if (Field_EndLineNumber === undefined) return undefined;

	SetPath(Out, "range.end.line", Field_EndLineNumber + -1);

	const Field_EndColumn = ReadNumber(Value, "endColumn");

	if (Field_EndColumn === undefined) return undefined;

	SetPath(Out, "range.end.character", Field_EndColumn + -1);

	const Field_Message = ReadText(Value, "message");

	if (Field_Message === undefined) return undefined;

	SetPath(Out, "message", Field_Message);

	const Field_Severity = ReadNumber(Value, "severity");

	if (Field_Severity === undefined) return undefined;

	SetPath(Out, "severity", SeverityFromMarker(Field_Severity));

	const Field_Source = ReadText(Value, "source");

	if (Field_Source !== undefined) SetPath(Out, "source", Field_Source);

	const Field_Code = ReadValue(Value, "code");

	if (Field_Code !== undefined) SetPath(Out, "code", Field_Code);

	const Field_Tags = ReadValue(Value, "tags");

	if (Field_Tags !== undefined) SetPath(Out, "tags", Field_Tags);

	const Field_RelatedInformation = ReadValue(Value, "relatedInformation");

	if (Field_RelatedInformation !== undefined) SetPath(Out, "relatedInformation", Field_RelatedInformation);

	return Out;
};

export const MarkdownStringFromUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Value_ = ReadText(Value, "value");

	if (Value_ === undefined) return undefined;

	Out["value"] = Value_;

	const IsTrusted = ReadBoolean(Value, "isTrusted");

	if (IsTrusted !== undefined) Out["isTrusted"] = IsTrusted;

	const SupportThemeIcons = ReadBoolean(Value, "supportThemeIcons");

	if (SupportThemeIcons !== undefined) Out["supportThemeIcons"] = SupportThemeIcons;

	const SupportHTML = ReadBoolean(Value, "supportHtml");

	if (SupportHTML !== undefined) Out["supportHtml"] = SupportHTML;

	const BaseURI = ReadValue(Value, "baseUri");

	if (BaseURI !== undefined) Out["baseUri"] = BaseURI;

	return Out;
};

export const MarkdownStringToUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Field_Value = ReadText(Value, "value");

	if (Field_Value === undefined) return undefined;

	SetPath(Out, "value", Field_Value);

	const Field_IsTrusted = ReadBoolean(Value, "isTrusted");

	if (Field_IsTrusted !== undefined) SetPath(Out, "isTrusted", Field_IsTrusted);

	const Field_SupportThemeIcons = ReadBoolean(Value, "supportThemeIcons");

	if (Field_SupportThemeIcons !== undefined) SetPath(Out, "supportThemeIcons", Field_SupportThemeIcons);

	const Field_SupportHTML = ReadBoolean(Value, "supportHtml");

	if (Field_SupportHTML !== undefined) SetPath(Out, "supportHtml", Field_SupportHTML);

	const Field_BaseURI = ReadValue(Value, "baseUri");

	if (Field_BaseURI !== undefined) SetPath(Out, "baseUri", Field_BaseURI);

	return Out;
};

export const NotebookRangeFromUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Start = ReadNumber(Value, "start");

	if (Start === undefined) return undefined;

	Out["start"] = Start + 0;

	const End = ReadNumber(Value, "end");

	if (End === undefined) return undefined;

	Out["end"] = End + 0;

	return Out;
};

export const NotebookRangeToUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Field_Start = ReadNumber(Value, "start");

	if (Field_Start === undefined) return undefined;

	SetPath(Out, "start", Field_Start + 0);

	const Field_End = ReadNumber(Value, "end");

	if (Field_End === undefined) return undefined;

	SetPath(Out, "end", Field_End + 0);

	return Out;
};

export const DebugThreadFromUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const ID = ReadNumber(Value, "id");

	if (ID === undefined) return undefined;

	Out["id"] = ID + 0;

	const Name = ReadText(Value, "name");

	if (Name === undefined) return undefined;

	Out["name"] = Name;

	return Out;
};

export const DebugThreadToUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Field_ID = ReadNumber(Value, "id");

	if (Field_ID === undefined) return undefined;

	SetPath(Out, "id", Field_ID + 0);

	const Field_Name = ReadText(Value, "name");

	if (Field_Name === undefined) return undefined;

	SetPath(Out, "name", Field_Name);

	return Out;
};

export const DebugStackFrameFromUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const ID = ReadNumber(Value, "id");

	if (ID === undefined) return undefined;

	Out["id"] = ID + 0;

	const Name = ReadText(Value, "name");

	if (Name === undefined) return undefined;

	Out["name"] = Name;

	const SourceURI = ReadText(Value, "source.path");

	if (SourceURI !== undefined) Out["sourceUri"] = SourceURI;

	const Line = ReadNumber(Value, "line");

	if (Line === undefined) return undefined;

	Out["line"] = Line + 0;

	const Column = ReadNumber(Value, "column");

	if (Column === undefined) return undefined;

	Out["column"] = Column + 0;

	Out["threadId"] = 0;

	return Out;
};

export const DebugStackFrameToUpstream = (Value: any): any | undefined => {
	if (Value === null || Value === undefined || typeof Value !== "object") return undefined;

	const Out: any = {};

	const Field_ID = ReadNumber(Value, "id");

	if (Field_ID === undefined) return undefined;

	SetPath(Out, "id", Field_ID + 0);

	const Field_Name = ReadText(Value, "name");

	if (Field_Name === undefined) return undefined;

	SetPath(Out, "name", Field_Name);

	const Field_SourceURI = ReadText(Value, "sourceUri");

	if (Field_SourceURI !== undefined) SetPath(Out, "source.path", Field_SourceURI);

	const Field_Line = ReadNumber(Value, "line");

	if (Field_Line === undefined) return undefined;

	SetPath(Out, "line", Field_Line + 0);

	const Field_Column = ReadNumber(Value, "column");

	if (Field_Column === undefined) return undefined;

	SetPath(Out, "column", Field_Column + 0);

	return Out;
};
