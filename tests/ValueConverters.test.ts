/**
 * # Common/tests/ValueConverters.test.ts: generated upstream value converter round-trip and property tests.
 *
 * @module Common/tests/ValueConverters
 *
 * ## Contract
 *
 * - Every generated `{Family}FromUpstream` reads a VS Code value shape into the
 *   Land DTO wire shape and `{Family}ToUpstream` writes it back.
 * - Numeric bases follow the authored table: upstream positions are zero-based,
 *   the extHost marker/selection wire shapes are one-based.
 * - Severity maps `DiagnosticSeverity` (`Error=0` .. `Hint=3`) to
 *   `IMarkerData` (`8`, `4`, `2`, `1`) and back.
 *
 * ## Limits
 *
 * - Static property tests over generated functions only; no Mountain, Tauri or
 *   webview process is started.
 */

import { describe, expect, it } from "vitest";

import {
	DebugStackFrameFromUpstream,
	DebugStackFrameToUpstream,
	DebugThreadFromUpstream,
	DebugThreadToUpstream,
	DiagnosticFromUpstream,
	DiagnosticToUpstream,
	LocationFromUpstream,
	LocationToUpstream,
	MarkdownStringFromUpstream,
	MarkdownStringToUpstream,
	NotebookRangeFromUpstream,
	NotebookRangeToUpstream,
	PositionFromUpstream,
	PositionToUpstream,
	RangeFromUpstream,
	RangeToUpstream,
	SelectionFromUpstream,
	SelectionToUpstream,
	TextEditFromUpstream,
	TextEditToUpstream,
} from "../TypeScript/Generated/ValueConverters.js";

describe("ValueConverters", () => {
	it("round-trips Position over a coordinate grid", () => {
		for (let Line = 0; Line < 8; Line++) {
			for (let Character = 0; Character < 8; Character++) {
				const DTO = PositionFromUpstream({ line: Line, character: Character });

				expect(DTO).toEqual({ lineNumber: Line, column: Character });

				expect(PositionToUpstream(DTO)).toEqual({ line: Line, character: Character });
			}
		}
	});

	it("reads the private Position field spelling", () => {
		expect(PositionFromUpstream({ _line: 2, _character: 5 })).toEqual({ lineNumber: 2, column: 5 });
	});

	it("rejects a non-position value instead of defaulting", () => {
		expect(PositionFromUpstream(null)).toBeUndefined();

		expect(PositionFromUpstream({ line: 1 })).toBeUndefined();
	});

	it("round-trips Range and accepts the private field spelling", () => {
		const Ranges = [
			{ start: { line: 0, character: 0 }, end: { line: 0, character: 1 } },
			{ start: { line: 2, character: 3 }, end: { line: 4, character: 5 } },
			{ _start: { _line: 1, _character: 2 }, _end: { _line: 3, _character: 4 } },
		];

		for (const Range of Ranges) {
			const DTO = RangeFromUpstream(Range);

			expect(DTO).toBeDefined();

			expect(RangeFromUpstream(RangeToUpstream(DTO))).toEqual(DTO);
		}
	});

	it("maps Selection anchor/active to the one-based vanilla selection wire and back", () => {
		const Selection = { anchor: { line: 1, character: 2 }, active: { line: 3, character: 4 } };

		const DTO = SelectionFromUpstream(Selection);

		expect(DTO).toEqual({
			selectionStartLineNumber: 2,
			selectionStartColumn: 3,
			positionLineNumber: 4,
			positionColumn: 5,
		});

		expect(SelectionToUpstream(DTO)).toEqual(Selection);
	});

	it("round-trips Location through a URI-like value", () => {
		const URI = { toString: () => "file:///workspace/a.ts" };

		const DTO = LocationFromUpstream({
			uri: URI,
			range: { start: { line: 0, character: 0 }, end: { line: 1, character: 2 } },
		});

		expect(DTO).toEqual({
			uri: "file:///workspace/a.ts",
			range: { startLineNumber: 0, startColumn: 0, endLineNumber: 1, endColumn: 2 },
		});

		expect(LocationToUpstream(DTO)).toEqual({
			uri: "file:///workspace/a.ts",
			range: {
				start: { line: 0, character: 0 },
				end: { line: 1, character: 2 },
			},
		});
	});

	it("round-trips TextEdit", () => {
		const DTO = TextEditFromUpstream({
			range: { start: { line: 0, character: 1 }, end: { line: 0, character: 2 } },
			newText: "replacement",
		});

		expect(DTO).toEqual({
			range: { startLineNumber: 0, startColumn: 1, endLineNumber: 0, endColumn: 2 },
			newText: "replacement",
		});

		expect(TextEditToUpstream(DTO)).toEqual({
			range: { start: { line: 0, character: 1 }, end: { line: 0, character: 2 } },
			newText: "replacement",
		});
	});

	it("maps every Diagnostic severity to IMarkerData and back", () => {
		const Pairs: ReadonlyArray<readonly [number, number]> = [
			[0, 8],
			[1, 4],
			[2, 2],
			[3, 1],
		];

		for (const [Upstream, Marker] of Pairs) {
			const DTO = DiagnosticFromUpstream({
				range: { start: { line: 0, character: 0 }, end: { line: 1, character: 1 } },
				message: "m",
				severity: Upstream,
				source: "s",
				code: "c",
				tags: [1],
				relatedInformation: [{ message: "r" }],
			});

			expect(DTO).toEqual({
				startLineNumber: 1,
				startColumn: 1,
				endLineNumber: 2,
				endColumn: 2,
				message: "m",
				severity: Marker,
				source: "s",
				code: "c",
				tags: [1],
				relatedInformation: [{ message: "r" }],
			});

			const Back = DiagnosticToUpstream(DTO);

			expect(Back).toEqual({
				range: { start: { line: 0, character: 0 }, end: { line: 1, character: 1 } },
				message: "m",
				severity: Upstream,
				source: "s",
				code: "c",
				tags: [1],
				relatedInformation: [{ message: "r" }],
			});
		}
	});

	it("refuses an unknown Diagnostic severity", () => {
		expect(
			DiagnosticFromUpstream({
				range: { start: { line: 0, character: 0 }, end: { line: 0, character: 0 } },
				message: "m",
				severity: 9,
			}),
		).toBeUndefined();
	});

	it("round-trips MarkdownString optional fields", () => {
		const DTO = MarkdownStringFromUpstream({
			value: "**bold**",
			isTrusted: true,
			supportThemeIcons: false,
			supportHtml: true,
			baseUri: "file:///a",
		});

		expect(DTO).toEqual({
			value: "**bold**",
			isTrusted: true,
			supportThemeIcons: false,
			supportHtml: true,
			baseUri: "file:///a",
		});

		expect(MarkdownStringToUpstream(DTO)).toEqual({
			value: "**bold**",
			isTrusted: true,
			supportThemeIcons: false,
			supportHtml: true,
			baseUri: "file:///a",
		});
	});

	it("round-trips NotebookRange, DebugThread and DebugStackFrame", () => {
		const Range = NotebookRangeFromUpstream({ start: 1, end: 4 });

		expect(Range).toEqual({ start: 1, end: 4 });

		expect(NotebookRangeToUpstream(Range)).toEqual({ start: 1, end: 4 });

		const Thread = DebugThreadFromUpstream({ id: 3, name: "main" });

		expect(Thread).toEqual({ id: 3, name: "main" });

		expect(DebugThreadToUpstream(Thread)).toEqual({ id: 3, name: "main" });

		const Frame = DebugStackFrameFromUpstream({
			id: 8,
			name: "frame",
			source: { path: "file:///a.ts" },
			line: 2,
			column: 3,
		});

		expect(Frame).toEqual({
			id: 8,
			name: "frame",
			sourceUri: "file:///a.ts",
			line: 2,
			column: 3,
			threadId: 0,
		});

		expect(DebugStackFrameToUpstream(Frame)).toEqual({
			id: 8,
			name: "frame",
			source: { path: "file:///a.ts" },
			line: 2,
			column: 3,
		});
	});
});
