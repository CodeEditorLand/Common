/**
 * # Common/tests/ResolveLanguage.test.ts: runtime locale language resolver contract tests.
 *
 * @module Common/tests/ResolveLanguage.test
 *
 * ## Contract
 *
 * - `NormalizeLanguage` maps POSIX encodings/modifiers, English variants, Chinese
 *   variants, `pt-br` and generic language subtags to the VS Code language-pack
 *   spelling; non-string and empty values yield `en`.
 * - `ResolveLanguage` precedence is configured locale, `VSCODE_NLS_CONFIG`
 *   (`resolvedLanguage`/`userLocale`/`locale`), `VSLANG`, `LC_ALL`,
 *   `LC_MESSAGES`, `LANG`, fallback, then `en`; malformed NLS JSON is ignored.
 * - `MUST` run under `vitest`, importing `TypeScript/Function/ResolveLanguage.ts`.
 *
 * ## Limits
 *
 * - Does not read real process environment variables: candidates are passed in.
 */

import { describe, expect, it } from "vitest";

import ResolveLanguage, {
	NormalizeLanguage,
} from "../TypeScript/Function/ResolveLanguage.js";

describe("NormalizeLanguage", () => {
	it("normalizes POSIX encodings, modifiers and language subtags", () => {
		expect(NormalizeLanguage("de_DE.UTF-8")).toBe("de");

		expect(NormalizeLanguage("de_DE.UTF-8@euro")).toBe("de");

		expect(NormalizeLanguage("zh_CN.UTF-8")).toBe("zh-cn");

		expect(NormalizeLanguage("zh-Hant-HK")).toBe("zh-tw");

		expect(NormalizeLanguage("zh-Hant")).toBe("zh-tw");

		expect(NormalizeLanguage("pt_BR")).toBe("pt-br");

		expect(NormalizeLanguage("pt_PT")).toBe("pt");

		expect(NormalizeLanguage("fr_FR")).toBe("fr");
	});

	it("collapses English, C, POSIX, empty and non-string values to en", () => {
		expect(NormalizeLanguage("en_US")).toBe("en");

		expect(NormalizeLanguage("en-GB")).toBe("en");

		expect(NormalizeLanguage("C")).toBe("en");

		expect(NormalizeLanguage("POSIX")).toBe("en");

		expect(NormalizeLanguage("")).toBe("en");

		expect(NormalizeLanguage("   ")).toBe("en");

		expect(NormalizeLanguage(undefined)).toBe("en");

		expect(NormalizeLanguage(42)).toBe("en");
	});
});

describe("ResolveLanguage", () => {
	it("prefers the configured locale over every environment candidate", () => {
		expect(
			ResolveLanguage("de_DE.UTF-8", {
				VSCODE_NLS_CONFIG: JSON.stringify({
					resolvedLanguage: "zh_CN",
				}),

				VSLANG: "fr_FR",

				LANG: "es_ES",
			}),
		).toBe("de");
	});

	it("reads VSCODE_NLS_CONFIG keys in resolvedLanguage, userLocale, locale order", () => {
		expect(
			ResolveLanguage(undefined, {
				VSCODE_NLS_CONFIG: JSON.stringify({
					locale: "fr",

					resolvedLanguage: "zh_CN",

					userLocale: "de",
				}),

				VSLANG: "pt_BR",
			}),
		).toBe("zh-cn");

		expect(
			ResolveLanguage(undefined, {
				VSCODE_NLS_CONFIG: JSON.stringify({ userLocale: "pt_BR" }),

				VSLANG: "fr",
			}),
		).toBe("pt-br");

		expect(
			ResolveLanguage(undefined, {
				VSCODE_NLS_CONFIG: JSON.stringify({ locale: "ja" }),

				VSLANG: "fr",
			}),
		).toBe("ja");
	});

	it("ignores malformed NLS config and falls through VSLANG, LC_ALL, LC_MESSAGES, LANG", () => {
		expect(
			ResolveLanguage(undefined, {
				VSCODE_NLS_CONFIG: "{not json",

				VSLANG: "fr_FR",

				LC_ALL: "pt_BR.UTF-8",

				LANG: "C",
			}),
		).toBe("fr");

		expect(
			ResolveLanguage(undefined, {
				LC_ALL: "pt_BR.UTF-8",

				LANG: "C",
			}),
		).toBe("pt-br");

		expect(
			ResolveLanguage(undefined, {
				LC_MESSAGES: "zh_TW.UTF-8",

				LANG: "C",
			}),
		).toBe("zh-tw");

		expect(ResolveLanguage(undefined, { LANG: "es_ES" })).toBe("es");
	});

	it("falls back to the host fallback and then en", () => {
		// A present POSIX `C` candidate normalizes to `en` and wins over the
		// host fallback, matching the previous Wind/Cocoon behavior.
		expect(ResolveLanguage(undefined, { LANG: "C" }, "fr_CA")).toBe("en");

		expect(ResolveLanguage(undefined, { LANG: "   " }, "fr_CA")).toBe(
			"fr",
		);

		expect(ResolveLanguage(undefined, {}, "en_US")).toBe("en");

		expect(ResolveLanguage(undefined, {})).toBe("en");

		expect(ResolveLanguage("", { VSLANG: "   " })).toBe("en");
	});
});
