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
 *   (`Element/Common/TypeScript/Generated/Contract/CrossLanguage/<Family>.ts`,
 *   re-exported by the `CrossLanguage.ts` compatibility barrel), not by
 *   hand-written Common normalizers.
 * - Does not exercise Mountain/Sky runtime senders; the wire shapes are taken
 *   from the static inventory in the consolidation report.
 */

import { describe, expect, it } from "vitest";

import DecodeStorageValue from "../TypeScript/Function/DecodeStorageValue.js";

import EncodeStorageValue from "../TypeScript/Function/EncodeStorageValue.js";

import NormalizeURIKey, {
	NormalizeURIComponents,
} from "../TypeScript/Function/NormalizeURIKey.js";

describe("NormalizeURIKey", () => {
	it("maps renderer text, components, tagged external/href and fsPath to one Windows drive key", () => {
		const Expected = "file:///d:/Developer/work/a.ts";

		expect(NormalizeURIKey("file:///d%3A/Developer/work/a.ts")).toBe(
			Expected,
		);

		expect(
			NormalizeURIKey({
				path: "/D:/Developer/work/a.ts",
				scheme: "file",
			}),
		).toBe(Expected);

		expect(
			NormalizeURIKey({ external: "file:///d%3A/Developer/work/a.ts" }),
		).toBe(Expected);

		expect(
			NormalizeURIKey({ href: "file:///D:/Developer/work/a.ts" }),
		).toBe(Expected);

		expect(
			NormalizeURIKey({
				fsPath: "D:\\Developer\\work\\a.ts",
				scheme: "file",
			}),
		).toBe(Expected);

		expect(
			NormalizeURIKey({
				path: "/d%3A/Developer/work/a.ts",
				scheme: "file",
			}),
		).toBe(Expected);
	});

	it("decodes percent-encoded path segments and keeps malformed escapes raw", () => {
		expect(
			NormalizeURIKey("file:///c%3A/Source/Z%C3%BCrich%20or%20Zurich.ts"),
		).toBe(
			NormalizeURIKey({
				path: "/C:/Source/Zürich or Zurich.ts",
				scheme: "file",
			}),
		);

		expect(
			NormalizeURIKey({ path: "/c%3A/bad%ZZ.ts", scheme: "file" }),
		).toBe("file:///c%3A/bad%ZZ.ts");

		expect(NormalizeURIKey("file:///c%3A/bad%ZZ.ts")).toBe(
			"file:///c%3A/bad%ZZ.ts",
		);
	});

	it("normalizes scheme and authority case and splits a file UNC host", () => {
		expect(
			NormalizeURIKey({
				authority: "SERVER",
				path: "/share/x",
				scheme: "FILE",
			}),
		).toBe("file://server/share/x");

		expect(NormalizeURIKey("FILE://SERVER/share/x")).toBe(
			"file://server/share/x",
		);

		expect(
			NormalizeURIKey({ fsPath: "\\\\SERVER\\share\\x", scheme: "file" }),
		).toBe("file://server/share/x");

		expect(
			NormalizeURIKey({
				authority: "SSH-remote+Host",
				path: "/a",
				scheme: "vscode-remote",
			}),
		).toBe("vscode-remote://ssh-remote+host/a");
	});

	it("keeps query and fragment for string and component shapes", () => {
		const Expected = "git:///c:/repo/a.ts?ref=HEAD#L1";

		expect(NormalizeURIKey("git:/c:/repo/a.ts?ref=HEAD#L1")).toBe(Expected);

		expect(
			NormalizeURIKey({
				fragment: "#L1",
				path: "/C:/repo/a.ts",
				query: "?ref=HEAD",
				scheme: "git",
			}),
		).toBe(Expected);

		expect(NormalizeURIKey("untitled:Untitled-1")).toBe(
			NormalizeURIKey({ path: "Untitled-1", scheme: "untitled" }),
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

describe("NormalizeURIComponents", () => {
	it("decodes Windows drive URLs and percent-encoded path segments into components", () => {
		expect(
			NormalizeURIComponents(
				"file:///D%3A/Developer/work/a%20b.ts?x=1#L2",
			),
		).toEqual({
			authority: "",

			fragment: "L2",

			path: "/D:/Developer/work/a b.ts",

			query: "x=1",

			scheme: "file",
		});

		expect(NormalizeURIComponents("file:///D:/a/b.ts")).toMatchObject({
			authority: "",

			fragment: "",

			path: "/D:/a/b.ts",

			query: "",

			scheme: "file",
		});
	});

	it("converts tagged external/href and native fsPath records to the same component shape", () => {
		const Expected = {
			authority: "",

			fragment: "",

			path: "/D:/Developer/work/a.ts",

			query: "",

			scheme: "file",
		};

		expect(
			NormalizeURIComponents({
				external: "file:///D:/Developer/work/a.ts",
			}),
		).toEqual(Expected);

		expect(
			NormalizeURIComponents({ href: "file:///D:/Developer/work/a.ts" }),
		).toEqual(Expected);

		expect(
			NormalizeURIComponents({
				fsPath: "D:\\Developer\\work\\a.ts",
			}),
		).toEqual(Expected);

		expect(
			NormalizeURIComponents({
				path: "D:\\Developer\\work\\a.ts",
			}),
		).toEqual(Expected);

		// A `{scheme, path}` component record keeps its raw path (Cocoon's
		// component DTO contract); only native `{fsPath}`/`{path}` records and
		// URL text are slash-normalized.
		expect(
			NormalizeURIComponents({
				path: "D:\\Developer\\work\\a.ts",

				scheme: "file",
			}),
		).toMatchObject({
			path: "D:\\Developer\\work\\a.ts",

			scheme: "file",
		});
	});

	it("keeps component case and raw component paths while defaulting absent fields", () => {
		expect(
			NormalizeURIComponents({
				authority: "SERVER",

				fragment: "Frag",

				path: "/D%3A/Developer/a%20b.ts",

				query: "Ref=HEAD",

				scheme: "FILE",
			}),
		).toEqual({
			authority: "SERVER",

			fragment: "Frag",

			path: "/D%3A/Developer/a%20b.ts",

			query: "Ref=HEAD",

			scheme: "FILE",
		});

		expect(
			NormalizeURIComponents({ path: "/a", scheme: "untitled" }),
		).toEqual({
			authority: "",

			fragment: "",

			path: "/a",

			query: "",

			scheme: "untitled",
		});
	});

	it("keeps malformed escapes raw by default and throws only in strict mode", () => {
		expect(NormalizeURIComponents("file:///D:/bad%ZZ.ts")).toMatchObject({
			path: "/D:/bad%ZZ.ts",

			scheme: "file",
		});

		expect(() =>
			NormalizeURIComponents("file:///D:/bad%ZZ.ts", true),
		).toThrow();

		expect(() => NormalizeURIComponents("not a uri", true)).toThrow();

		expect(NormalizeURIComponents("not a uri")).toBe("not a uri");
	});

	it("returns nullish, empty and non-URI values unchanged", () => {
		for (const Value of [
			null,

			undefined,

			"",

			42,

			{},

			{ scheme: "file" },

			{ fsPath: 42 },
		]) {
			expect(NormalizeURIComponents(Value)).toEqual(Value);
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
