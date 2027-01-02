/**
 * # Common/tests/URISchemeRegistry.test.ts: URI-scheme registry lookup, authority/path and origin policy behavior tests.
 *
 * @module Common/tests/URISchemeRegistry
 *
 * ## Contract
 *
 * - `FindURISchemeRow` resolves exact, prefix and fallback rows ignoring case.
 * - `ValidateURISchemeAuthorityPath` enforces each row's authority/path rule.
 * - `IsExternalOpenScheme`, `IsWebviewReservedScheme`, `URISchemeOriginAllows`
 *   and `URISchemeNavigationAllows` expose capability and origin policy.
 * - `ResolveURIScheme`/`OriginMayUseURIScheme` compose `NormalizeURIKey`,
 *   `NormalizeURIComponents`, `Origin` and the generated registry.
 *
 * ## Limits
 *
 * - Static registry policy only; does not start Mountain, Tauri or a webview.
 */

import { describe, expect, it } from "vitest";

import NormalizeURIKey from "../TypeScript/Function/NormalizeURIKey.js";
import { Origin } from "../TypeScript/Function/Origin.js";
import {
	OriginMayUseURIScheme,
	ResolveURIScheme,
} from "../TypeScript/Function/URIScheme.js";
import {
	FindURISchemeRow,
	IsExternalOpenScheme,
	IsURISchemeSyntax,
	IsWebviewReservedScheme,
	URISchemeNavigationAllows,
	URISchemeOriginAllows,
	URISchemes,
	ValidateURISchemeAuthorityPath,
} from "../TypeScript/Generated/URISchemeRegistry.js";

const ExternalOpenSchemes = [
	"http",

	"https",

	"mailto",

	"ftp",

	"ftps",

	"tel",

	"callto",

	"sms",

	"ssh",

	"slack",

	"teams",

	"zoommtg",

	"x-github-client",

	"github-windows",

	"vsls",
];

describe("generated URI-scheme registry", () => {
	it("resolves every generated exact, prefix and fallback row", () => {
		for (const Row of URISchemes) {
			if (Row.Body.Match === "Exact") {
				expect(FindURISchemeRow(Row.Body.Scheme.toUpperCase())).toEqual(
					Row,
				);
			} else if (Row.Body.Match === "Prefix") {
				expect(
					FindURISchemeRow(Row.Body.Scheme.replace("*", "probe")),
				).toEqual(Row);
			} else {
				expect(FindURISchemeRow("unregistered-scheme")).toEqual(Row);
			}
		}
	});

	it("resolves exact, prefix and fallback rows ignoring case", () => {
		expect(FindURISchemeRow("FILE").Body.Symbol).toBe("File");

		expect(FindURISchemeRow("vscode-userdata").Body.Symbol).toBe(
			"VSCodeUserData",
		);

		expect(FindURISchemeRow("vscode-chat-code-block").Body.Symbol).toBe(
			"VSCodeFamily",
		);

		expect(FindURISchemeRow("my-extension").Body.Symbol).toBe("Custom");

		expect(FindURISchemeRow("untitled").Body.Authority).toBe("Forbidden");

		expect(FindURISchemeRow("untitled").Body.Path).toBe("Opaque");
	});

	it("owns the single external-open scheme predicate", () => {
		for (const Scheme of ExternalOpenSchemes) {
			expect(IsExternalOpenScheme(Scheme), Scheme).toBe(true);
		}

		for (const Scheme of [
			"file",

			"untitled",

			"vscode",

			"vscode-userdata",

			"sky",

			"cocoon",

			"my-extension",
		]) {
			expect(IsExternalOpenScheme(Scheme), Scheme).toBe(false);
		}
	});

	it("enforces authority and path rules", () => {
		expect(
			ValidateURISchemeAuthorityPath("file", "server", "/share/x"),
		).toBe(true);

		expect(ValidateURISchemeAuthorityPath("file", "", "C:/a.ts")).toBe(
			true,
		);

		expect(
			ValidateURISchemeAuthorityPath("file", "", "relative/a.ts"),
		).toBe(false);

		expect(
			ValidateURISchemeAuthorityPath("untitled", "", "Untitled-1"),
		).toBe(true);

		expect(
			ValidateURISchemeAuthorityPath("untitled", "", "/absolute"),
		).toBe(false);

		expect(
			ValidateURISchemeAuthorityPath("untitled", "host", "Untitled-1"),
		).toBe(false);

		expect(ValidateURISchemeAuthorityPath("vscode-remote", "", "/a")).toBe(
			false,
		);

		expect(
			ValidateURISchemeAuthorityPath(
				"vscode-remote",

				"ssh-remote+host",

				"/a",
			),
		).toBe(true);

		expect(
			ValidateURISchemeAuthorityPath("vscode-userdata", "host", "/a"),
		).toBe(false);

		expect(
			ValidateURISchemeAuthorityPath("vscode-webview", "", "/index.html"),
		).toBe(false);

		expect(
			ValidateURISchemeAuthorityPath(
				"vscode-webview",

				"webview-id",

				"/index.html",
			),
		).toBe(true);

		expect(ValidateURISchemeAuthorityPath("sky", "scm", "/register")).toBe(
			true,
		);
	});

	it("owns webview navigation and custom-protocol policy", () => {
		expect(IsWebviewReservedScheme("http")).toBe(true);

		expect(IsWebviewReservedScheme("file")).toBe(true);

		expect(IsWebviewReservedScheme("fcd")).toBe(false);

		expect(URISchemeNavigationAllows("tauri", undefined, [])).toBe(true);

		expect(URISchemeNavigationAllows("http", "localhost", [])).toBe(true);

		expect(URISchemeNavigationAllows("http", "example.com", [])).toBe(
			false,
		);

		expect(URISchemeNavigationAllows("vscode-webview", undefined, [])).toBe(
			false,
		);

		expect(
			URISchemeNavigationAllows("vscode-webview", undefined, [
				"vscode-webview",
			]),
		).toBe(true);

		expect(URISchemeNavigationAllows("my-extension", undefined, [])).toBe(
			false,
		);

		expect(
			URISchemeNavigationAllows("my-extension", undefined, [
				"my-extension",
			]),
		).toBe(true);
	});

	it("enforces ingress-origin policy through Origin values", () => {
		expect(URISchemeOriginAllows("file", Origin.Native)).toBe(true);

		expect(URISchemeOriginAllows("fcd", Origin.Wind)).toBe(false);

		expect(URISchemeOriginAllows("fcd", Origin.Native)).toBe(true);

		expect(URISchemeOriginAllows("vscode-userdata", Origin.ExtHost)).toBe(
			false,
		);

		expect(URISchemeOriginAllows("my-extension", Origin.ExtHost)).toBe(
			true,
		);

		expect(IsURISchemeSyntax("my-extension")).toBe(true);

		expect(IsURISchemeSyntax("1bad")).toBe(false);
	});
});

describe("ResolveURIScheme adapter", () => {
	it("resolves normalized keys and reports origin and authority/path validity", () => {
		const ResolvedFile = ResolveURIScheme(
			"file:///d%3A/Developer/work/a.ts",

			Origin.Wind,
		);

		expect(ResolvedFile?.Body.Key).toBe(
			NormalizeURIKey({
				path: "/D:/Developer/work/a.ts",
				scheme: "file",
			}),
		);

		expect(ResolvedFile?.Body.Scheme).toBe("file");

		expect(ResolvedFile?.Body.Row.Body.Symbol).toBe("File");

		expect(ResolvedFile?.Body.Valid).toBe(true);

		expect(ResolvedFile?.Body.OriginAllowed).toBe(true);

		const ResolvedUntitled = ResolveURIScheme(
			"untitled:Untitled-1",

			Origin.ExtHost,
		);

		expect(ResolvedUntitled?.Body.Scheme).toBe("untitled");

		expect(ResolvedUntitled?.Body.Authority).toBe("");

		expect(ResolvedUntitled?.Body.Path).toBe("Untitled-1");

		expect(ResolvedUntitled?.Body.Valid).toBe(true);

		const ResolvedSky = ResolveURIScheme(
			"sky://decorations/changed",

			Origin.Wind,
		);

		expect(ResolvedSky?.Body.Row.Body.Symbol).toBe("Sky");

		expect(ResolvedSky?.Body.Valid).toBe(true);

		expect(
			ResolveURIScheme(
				"vscode-remote://ssh-remote+host/a",

				Origin.Wind,
			)?.Body.Valid,
		).toBe(true);

		const ResolvedCustom = ResolveURIScheme(
			"my-extension:/a/b",

			Origin.ExtHost,
		);

		expect(ResolvedCustom?.Body.Row.Body.Symbol).toBe("Custom");

		expect(ResolvedCustom?.Body.OriginAllowed).toBe(true);
	});

	it("returns undefined for non-URI input and denies disallowed origins", () => {
		for (const Invalid of [
			"D:\\Developer\\a.ts",

			"/tmp/a.ts",

			"",

			null,

			undefined,

			{},
		]) {
			expect(ResolveURIScheme(Invalid, Origin.Wind)).toBeUndefined();
		}

		expect(OriginMayUseURIScheme("fcd://localhost/x", Origin.Wind)).toBe(
			false,
		);

		expect(OriginMayUseURIScheme("fcd://localhost/x", Origin.Native)).toBe(
			true,
		);

		expect(
			OriginMayUseURIScheme(
				"vscode-userdata:/User/a.json",

				Origin.ExtHost,
			),
		).toBe(false);

		expect(OriginMayUseURIScheme("my-extension:/a", Origin.ExtHost)).toBe(
			true,
		);
	});
});
