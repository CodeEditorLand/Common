/**
 * # Common/tests/URICodec.test.ts: shared URI-key and storage-state-text codec contract tests.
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
 *
 * ## Limits
 *
 * - StatusBar/SourceControl/Storage-entry DTO normalization is owned by the
 *   generated CrossLanguage contract codecs
 *   (`Element/Sky/Source/Generated/Contract/CrossLanguage.ts`), not by
 *   hand-written Common normalizers.
 * - Does not exercise Mountain/Sky runtime senders; the wire shapes are taken
 *   from the static inventory in the consolidation report.
 */

import { describe, expect, it } from "vitest";

import DecodeStorageValue from "../TypeScript/Function/DecodeStorageValue.js";

import EncodeStorageValue from "../TypeScript/Function/EncodeStorageValue.js";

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
