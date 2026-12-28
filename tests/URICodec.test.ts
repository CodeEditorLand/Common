/**
 * # Common/tests/URICodec.test.ts: shared URI-key and DTO-boundary codec contract tests.
 *
 * @module Common/tests/URICodec.test
 *
 * ## Contract
 *
 * - `NormalizeURIKey` maps renderer URL text, renderer URI components, tagged
 *   `{external}`/`{href}` shapes and native `{fsPath}` records for the same
 *   Windows drive file to one key with a lowercased drive letter and decoded
 *   percent escapes.
 * - It lowercases scheme and authority, keeps query/fragment, splits a `file`
 *   UNC host into the authority, preserves malformed escapes, and returns
 *   `undefined` for non-URI input.
 * - `EncodeStorageValue`/`DecodeStorageValue` round-trip every JSON value
 *   (including strings) and surface legacy unquoted text as `RawText`.
 * - `NormalizeStatusBarEntry`, `NormalizeSCMResource` and
 *   `NormalizeDiagnosticMarker` produce the same typed record from the named
 *   and positional/alias wire shapes and are idempotent.
 *
 * ## Limits
 *
 * - Does not exercise Mountain/Sky runtime senders; the wire shapes are taken
 *   from the static inventory in the consolidation report.
 */

import { describe, expect, it } from "vitest";

import DecodeStorageValue from "../TypeScript/Function/DecodeStorageValue.js";

import EncodeStorageValue from "../TypeScript/Function/EncodeStorageValue.js";

import NormalizeDiagnosticMarker from "../TypeScript/Function/NormalizeDiagnosticMarker.js";

import NormalizeSCMResource from "../TypeScript/Function/NormalizeSCMResource.js";

import NormalizeStatusBarEntry from "../TypeScript/Function/NormalizeStatusBarEntry.js";

import NormalizeURIKey from "../TypeScript/Function/NormalizeURIKey.js";

describe("NormalizeURIKey", () => {
	it("maps renderer text, components, tagged external/href and fsPath to one Windows drive key", () => {
		const Expected = "file:///d:/Developer/work/a.ts";

		expect(NormalizeURIKey("file:///d%3A/Developer/work/a.ts")).toBe(
			Expected,
		);

		expect(
			NormalizeURIKey({ scheme: "file", path: "/D:/Developer/work/a.ts" }),
		).toBe(Expected);

		expect(
			NormalizeURIKey({ external: "file:///d%3A/Developer/work/a.ts" }),
		).toBe(Expected);

		expect(
			NormalizeURIKey({ href: "file:///D:/Developer/work/a.ts" }),
		).toBe(Expected);

		expect(
			NormalizeURIKey({
				scheme: "file",
				fsPath: "D:\\Developer\\work\\a.ts",
			}),
		).toBe(Expected);

		expect(
			NormalizeURIKey({ scheme: "file", path: "/d%3A/Developer/work/a.ts" }),
		).toBe(Expected);
	});

	it("decodes percent-encoded path segments and keeps malformed escapes raw", () => {
		expect(NormalizeURIKey("file:///c%3A/Source/Z%C3%BCrich%20or%20Zurich.ts")).toBe(
			NormalizeURIKey({ scheme: "file", path: "/C:/Source/Zürich or Zurich.ts" }),
		);

		expect(NormalizeURIKey({ scheme: "file", path: "/c%3A/bad%ZZ.ts" })).toBe(
			"file:///c%3A/bad%ZZ.ts",
		);

		expect(NormalizeURIKey("file:///c%3A/bad%ZZ.ts")).toBe(
			"file:///c%3A/bad%ZZ.ts",
		);
	});

	it("normalizes scheme and authority case and splits a file UNC host", () => {
		expect(
			NormalizeURIKey({ scheme: "FILE", authority: "SERVER", path: "/share/x" }),
		).toBe("file://server/share/x");

		expect(NormalizeURIKey("FILE://SERVER/share/x")).toBe(
			"file://server/share/x",
		);

		expect(
			NormalizeURIKey({ scheme: "file", fsPath: "\\\\SERVER\\share\\x" }),
		).toBe("file://server/share/x");

		expect(
			NormalizeURIKey({ scheme: "vscode-remote", authority: "SSH-remote+Host", path: "/a" }),
		).toBe("vscode-remote://ssh-remote+host/a");
	});

	it("keeps query and fragment for string and component shapes", () => {
		const Expected = "git:///c:/repo/a.ts?ref=HEAD#L1";

		expect(NormalizeURIKey("git:/c:/repo/a.ts?ref=HEAD#L1")).toBe(Expected);

		expect(
			NormalizeURIKey({
				scheme: "git",
				path: "/C:/repo/a.ts",
				query: "?ref=HEAD",
				fragment: "#L1",
			}),
		).toBe(Expected);

		expect(NormalizeURIKey("untitled:Untitled-1")).toBe(
			NormalizeURIKey({ scheme: "untitled", path: "Untitled-1" }),
		);
	});

	it("returns undefined for non-URI input", () => {
		for (const Invalid of [
			"D:\\Developer\\a.ts",
			"/tmp/a.ts",
			"",
			null,
			undefined,
			42,
			["file:///d%3A/a.ts"],
			{ scheme: "file" },
			{},
		]) {
			expect(NormalizeURIKey(Invalid)).toBeUndefined();
		}
	});
});

describe("storage value codec", () => {
	it("round-trips every JSON value including strings", () => {
		for (const Value of [
			"hello",
			"123",
			"",
			123,
			true,
			false,
			null,
			{ Key: [1, 2, { Nested: "x" }] },
			[1, "x"],
		]) {
			const Text = EncodeStorageValue(Value);

			expect(Text, JSON.stringify(Value)).toBeTypeOf("string");

			expect(DecodeStorageValue(Text), JSON.stringify(Value)).toEqual({
				Kind: "JSON",
				Value,
			});
		}
	});

	it("surfaces legacy unquoted text as RawText and refuses non-JSON values", () => {
		expect(DecodeStorageValue("hello")).toEqual({
			Kind: "RawText",
			Text: "hello",
		});

		expect(DecodeStorageValue({ Already: "decoded" })).toEqual({
			Kind: "JSON",
			Value: { Already: "decoded" },
		});

		expect(EncodeStorageValue(undefined)).toBeUndefined();

		expect(EncodeStorageValue(() => {})).toBeUndefined();

		const Cyclic: Record<string, unknown> = {};

		Cyclic.self = Cyclic;

		expect(EncodeStorageValue(Cyclic)).toBeUndefined();
	});
});

describe("status bar entry codec", () => {
	it("normalizes named DTO aliases and boolean alignment flags", () => {
		const Entry = NormalizeStatusBarEntry({
			entryID: "prettier.status",
			text: "$(check) Prettier",
			name: "Prettier",
			tooltip: "Format",
			command: "prettier.format",
			color: "#fff",
			backgroundColor: { id: "statusBarItem.errorBackground" },
			isAlignedLeft: false,
			priority: 5,
			accessibilityInformation: { label: "Prettier" },
		});

		expect(Entry).toEqual({
			accessibilityInformation: { label: "Prettier" },
			alignment: "right",
			backgroundColor: { id: "statusBarItem.errorBackground" },
			color: "#fff",
			command: "prettier.format",
			id: "prettier.status",
			name: "Prettier",
			priority: 5,
			text: "$(check) Prettier",
			tooltip: "Format",
			visible: true,
		});

		expect(
			NormalizeStatusBarEntry({
				entryID: "left.entry",
				text: "Left",
				isAlignedLeft: true,
			}).alignment,
		).toBe("left");
	});

	it("produces the same typed entry from RPC and legacy field tuples", () => {
		const FromRPC = NormalizeStatusBarEntry([
			"entry.rpc",
			{ text: "Hello", name: "Ext", alignment: "RIGHT", priority: 2 },
		]);

		expect(FromRPC.id).toBe("entry.rpc");

		expect(FromRPC.alignment).toBe("right");

		expect(FromRPC.priority).toBe(2);

		const FromFields = NormalizeStatusBarEntry([
			"entry.legacy",
			"Legacy",
			"tip",
			"cmd.run",
			"#fff",
			"#000",
			1,
			7,
			{ label: "Legacy" },
		]);

		expect(FromFields).toEqual({
			accessibilityInformation: { label: "Legacy" },
			alignment: "right",
			backgroundColor: "#000",
			color: "#fff",
			command: "cmd.run",
			id: "entry.legacy",
			name: "extension",
			priority: 7,
			text: "Legacy",
			tooltip: "tip",
			visible: true,
		});

		expect(NormalizeStatusBarEntry({ id: "x", text: "x", visible: false }).visible).toBe(false);
	});
});

describe("SCM resource codec", () => {
	it("produces the same typed resource from the raw tuple and named object", () => {
		const FromTuple = NormalizeSCMResource([
			7,
			"file:///c%3A/repo/a.ts",
			["light.svg", "dark.svg"],
			"tip",
			true,
			false,
			"modified",
			"git.open",
			"orig",
			"mod",
		]);

		const FromObject = NormalizeSCMResource({
			handle: 7,
			resourceUri: "file:///c%3A/repo/a.ts",
			decorations: {
				icon: "light.svg",
				iconDark: "dark.svg",
				tooltip: "tip",
				strikeThrough: true,
				faded: false,
			},
			contextValue: "modified",
			command: "git.open",
			multiDiffEditorOriginalUri: "orig",
			multiDiffEditorModifiedUri: "mod",
		});

		expect(FromTuple).toEqual(FromObject);

		expect(FromTuple).toEqual({
			command: "git.open",
			contextValue: "modified",
			faded: false,
			handle: 7,
			icon: "light.svg",
			iconDark: "dark.svg",
			multiDiffEditorModifiedUri: "mod",
			multiDiffEditorOriginalUri: "orig",
			strikeThrough: true,
			tooltip: "tip",
			uri: "file:///c%3A/repo/a.ts",
		});

		expect(NormalizeURIKey(FromTuple.uri)).toBe("file:///c:/repo/a.ts");
	});

	it("falls back to the light icon and drops an empty context value", () => {
		expect(
			NormalizeSCMResource({ resourceUri: "file:///c%3A/a", contextValue: "", decorations: { icon: "only.svg" } }),
		).toEqual({
			command: undefined,
			contextValue: undefined,
			faded: false,
			handle: undefined,
			icon: "only.svg",
			iconDark: "only.svg",
			multiDiffEditorModifiedUri: undefined,
			multiDiffEditorOriginalUri: undefined,
			strikeThrough: false,
			tooltip: undefined,
			uri: "file:///c%3A/a",
		});
	});
});

describe("diagnostic marker codec", () => {
	const Wire = {
		message: "Type error",
		severity: 8,
		startLineNumber: 1,
		startColumn: 2,
		endLineNumber: 3,
		endColumn: 4,
		source: "ts",
		code: 2322,
		tags: [1, "x", 2],
		relatedInformation: [
			{
				resource: { scheme: "file", path: "/D:/a.ts" },
				message: "See here",
				startLineNumber: 1,
				startColumn: 1,
				endLineNumber: 1,
				endColumn: 2,
			},
		],
		modelVersionID: 9,
	};

	it("normalizes wire fields into the typed marker and is idempotent", () => {
		const Marker = NormalizeDiagnosticMarker(Wire)!;

		expect(Marker).toEqual({
			code: "2322",
			endColumn: 4,
			endLineNumber: 3,
			message: "Type error",
			modelVersionId: 9,
			relatedInformation: [
				{
					endColumn: 2,
					endLineNumber: 1,
					message: "See here",
					resource: { scheme: "file", path: "/D:/a.ts" },
					startColumn: 1,
					startLineNumber: 1,
				},
			],
			severity: 8,
			source: "ts",
			startColumn: 2,
			startLineNumber: 1,
			tags: [1, 2],
		});

		expect(NormalizeDiagnosticMarker(Marker)).toEqual(Marker);

		expect(NormalizeURIKey(Marker.relatedInformation![0]!.resource)).toBe(
			"file:///d:/a.ts",
		);
	});

	it("applies range and severity defaults and drops empty-message markers", () => {
		expect(NormalizeDiagnosticMarker({ message: "Only" })).toEqual({
			endColumn: 1,
			endLineNumber: 1,
			message: "Only",
			severity: 8,
			startColumn: 1,
			startLineNumber: 1,
		});

		expect(NormalizeDiagnosticMarker({ message: "" })).toBeUndefined();

		expect(NormalizeDiagnosticMarker(null)).toBeUndefined();

		expect(NormalizeDiagnosticMarker([])).toBeUndefined();
	});
});
