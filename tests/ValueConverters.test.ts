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

import * as GeneratedValueConverters from "../TypeScript/Generated/ValueConverters.js";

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

import {
	SelectionFromUpstream as CompactSelectionFromUpstream,
	SelectionToUpstream as CompactSelectionToUpstream,
} from "../TypeScript/Generated/ValueConverters/Selection.js";

describe("ValueConverters", () => {
	it("re-exports the per-family converter modules from the barrel", () => {
		expect(GeneratedValueConverters.SelectionFromUpstream).toBe(
			CompactSelectionFromUpstream,
		);

		expect(GeneratedValueConverters.SelectionToUpstream).toBe(
			CompactSelectionToUpstream,
		);

		expect(GeneratedValueConverters.PositionFromUpstream).toBeDefined();

		expect(
			GeneratedValueConverters.DebugStackFrameToUpstream,
		).toBeDefined();
	});

	it("round-trips Position over a coordinate grid", () => {
		for (let Line = 0; Line < 8; Line++) {
			for (let Character = 0; Character < 8; Character++) {
				const DTO = PositionFromUpstream({
					character: Character,
					line: Line,
				});

				expect(DTO).toEqual({ column: Character, lineNumber: Line });

				expect(PositionToUpstream(DTO)).toEqual({
					character: Character,
					line: Line,
				});
			}
		}
	});

	it("reads the private Position field spelling", () => {
		expect(PositionFromUpstream({ _character: 5, _line: 2 })).toEqual({
			column: 5,
			lineNumber: 2,
		});
	});

	it("rejects a non-position value instead of defaulting", () => {
		expect(PositionFromUpstream(null)).toBeUndefined();

		expect(PositionFromUpstream({ line: 1 })).toBeUndefined();
	});

	it("round-trips Range and accepts the private field spelling", () => {
		const Ranges = [
			{
				end: { character: 1, line: 0 },
				start: { character: 0, line: 0 },
			},
			{
				end: { character: 5, line: 4 },
				start: { character: 3, line: 2 },
			},
			{
				_end: { _character: 4, _line: 3 },
				_start: { _character: 2, _line: 1 },
			},
		];

		for (const Range of Ranges) {
			const DTO = RangeFromUpstream(Range);

			expect(DTO).toBeDefined();

			expect(RangeFromUpstream(RangeToUpstream(DTO))).toEqual(DTO);
		}
	});

	it("maps Selection anchor/active to the one-based vanilla selection wire and back", () => {
		const Selection = {
			active: { character: 4, line: 3 },
			anchor: { character: 2, line: 1 },
		};

		const DTO = SelectionFromUpstream(Selection);

		expect(DTO).toEqual({
			positionColumn: 5,
			positionLineNumber: 4,
			selectionStartColumn: 3,
			selectionStartLineNumber: 2,
		});

		expect(SelectionToUpstream(DTO)).toEqual(Selection);
	});

	it("round-trips Location through a URI-like value", () => {
		const DTO = LocationFromUpstream({
			range: {
				end: { character: 2, line: 1 },
				start: { character: 0, line: 0 },
			},
			uri: { toString: () => "file:///workspace/a.ts" },
		});

		expect(DTO).toEqual({
			range: {
				endColumn: 2,
				endLineNumber: 1,
				startColumn: 0,
				startLineNumber: 0,
			},
			uri: "file:///workspace/a.ts",
		});

		expect(LocationToUpstream(DTO)).toEqual({
			range: {
				end: { character: 2, line: 1 },
				start: { character: 0, line: 0 },
			},
			uri: "file:///workspace/a.ts",
		});
	});

	it("round-trips TextEdit", () => {
		const DTO = TextEditFromUpstream({
			newText: "replacement",
			range: {
				end: { character: 2, line: 0 },
				start: { character: 1, line: 0 },
			},
		});

		expect(DTO).toEqual({
			newText: "replacement",
			range: {
				endColumn: 2,
				endLineNumber: 0,
				startColumn: 1,
				startLineNumber: 0,
			},
		});

		expect(TextEditToUpstream(DTO)).toEqual({
			newText: "replacement",
			range: {
				end: { character: 2, line: 0 },
				start: { character: 1, line: 0 },
			},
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
				code: "c",
				message: "m",
				range: {
					end: { character: 1, line: 1 },
					start: { character: 0, line: 0 },
				},
				relatedInformation: [{ message: "r" }],
				severity: Upstream,
				source: "s",
				tags: [1],
			});

			expect(DTO).toEqual({
				code: "c",
				endColumn: 2,
				endLineNumber: 2,
				message: "m",
				relatedInformation: [{ message: "r" }],
				severity: Marker,
				source: "s",
				startColumn: 1,
				startLineNumber: 1,
				tags: [1],
			});

			expect(DiagnosticToUpstream(DTO)).toEqual({
				code: "c",
				message: "m",
				range: {
					end: { character: 1, line: 1 },
					start: { character: 0, line: 0 },
				},
				relatedInformation: [{ message: "r" }],
				severity: Upstream,
				source: "s",
				tags: [1],
			});
		}
	});

	it("refuses an unknown Diagnostic severity", () => {
		expect(
			DiagnosticFromUpstream({
				message: "m",
				range: {
					end: { character: 0, line: 0 },
					start: { character: 0, line: 0 },
				},
				severity: 9,
			}),
		).toBeUndefined();
	});

	it("round-trips MarkdownString optional fields", () => {
		const DTO = MarkdownStringFromUpstream({
			baseUri: "file:///a",
			isTrusted: true,
			supportHtml: true,
			supportThemeIcons: false,
			value: "**bold**",
		});

		expect(DTO).toEqual({
			baseUri: "file:///a",
			isTrusted: true,
			supportHtml: true,
			supportThemeIcons: false,
			value: "**bold**",
		});

		expect(MarkdownStringToUpstream(DTO)).toEqual({
			baseUri: "file:///a",
			isTrusted: true,
			supportHtml: true,
			supportThemeIcons: false,
			value: "**bold**",
		});
	});

	it("round-trips NotebookRange, DebugThread and DebugStackFrame", () => {
		const Range = NotebookRangeFromUpstream({ end: 4, start: 1 });

		expect(Range).toEqual({ end: 4, start: 1 });

		expect(NotebookRangeToUpstream(Range)).toEqual({ end: 4, start: 1 });

		const Thread = DebugThreadFromUpstream({ id: 3, name: "main" });

		expect(Thread).toEqual({ id: 3, name: "main" });

		expect(DebugThreadToUpstream(Thread)).toEqual({ id: 3, name: "main" });

		const Frame = DebugStackFrameFromUpstream({
			column: 3,
			id: 8,
			line: 2,
			name: "frame",
			source: { path: "file:///a.ts" },
		});

		expect(Frame).toEqual({
			column: 3,
			id: 8,
			line: 2,
			name: "frame",
			sourceUri: "file:///a.ts",
			threadId: 0,
		});

		expect(DebugStackFrameToUpstream(Frame)).toEqual({
			column: 3,
			id: 8,
			line: 2,
			name: "frame",
			source: { path: "file:///a.ts" },
		});
	});
});
