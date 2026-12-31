/**
 * # Common/TypeScript/Function/ResolveLanguage.ts: the one runtime locale language resolver
 *
 * @module ResolveLanguage
 *
 * ## Contract
 *
 * - `NormalizeLanguage(<Value>) -> string`: normalizes one locale identifier to
 *   the VS Code language-pack spelling: trims, strips the POSIX encoding and
 *   modifier (`de_DE.UTF-8@euro` -> `de`), lowercases, maps `_` to `-`, treats
 *   `C`/`POSIX`/empty as `en`, collapses English variants to `en`, maps Chinese
 *   variants to `zh-cn`/`zh-tw` (Traditional for `hant`, `-tw`, `-hk`, `-mo`),
 *   keeps `pt-br`, and otherwise keeps only the language subtag
 *   (`de-de` -> `de`).
 * - `ResolveLanguage(<Configured>, <Environment>, <Fallback>) -> string`:
 *   precedence is a non-empty configured locale, then `VSCODE_NLS_CONFIG`
 *   (`resolvedLanguage`/`userLocale`/`locale`), then `VSLANG`, `LC_ALL`,
 *   `LC_MESSAGES` and `LANG` from `Environment`, then `Fallback`, defaulting to
 *   `en`; every candidate is normalized through `NormalizeLanguage`.
 * - `MUST` stay the one implementation consumed by Cocoon and Wind (and any
 *   other TS host) instead of per-Element copies; hosts own the environment
 *   reads and pass the candidate values in.
 *
 * ## Limits
 *
 * - Reads no environment, CLI or navigator itself: `Environment` and `Fallback`
 *   are supplied by the host (the process environment in Cocoon, `HostProcess.userEnv` and
 *   `navigator.language` in Wind).
 * - Malformed `VSCODE_NLS_CONFIG` JSON is ignored and the next candidate wins.
 * - A present `C`/`POSIX` environment candidate normalizes to `en` and wins
 *   over `Fallback`; only absent or blank candidates reach the fallback.
 * - Mirrors Mountain's `EnvironmentProvider::{NormalizeLanguage,ResolveLanguage}`
 *   behavior; the Rust and TypeScript owners are kept behaviorally aligned by
 *   their tests rather than shared code.
 * - Atom classification: `LanguageEnvironment` is a host-supplied candidate
 *   atom record and `ResolveLanguage` returns a language-tag string atom.
 */

/** Host locale environment candidates read by the caller. */
export type LanguageEnvironment = {
	readonly VSCODE_NLS_CONFIG?: string | undefined;

	readonly VSLANG?: string | undefined;

	readonly LC_ALL?: string | undefined;

	readonly LC_MESSAGES?: string | undefined;

	readonly LANG?: string | undefined;
};

const NonEmpty = (Value: unknown): Value is string =>
	typeof Value === "string" && Value.trim().length > 0;

/** Normalizes one locale identifier to the VS Code language-pack spelling. */
export const NormalizeLanguage = (Value: unknown): string => {
	const Raw = typeof Value === "string" ? Value.trim() : "";

	if (Raw.length === 0) return "en";

	const Normalized = ((Raw.split(".")[0] ?? "").split("@")[0] ?? "")
		.replace(/_/g, "-")
		.toLowerCase();

	if (Normalized.length === 0 || Normalized === "c" || Normalized === "posix")
		return "en";

	if (Normalized === "en" || Normalized.startsWith("en-")) return "en";

	if (Normalized === "zh" || Normalized.startsWith("zh-")) {
		return Normalized.includes("hant") || /-(tw|hk|mo)$/.test(Normalized)
			? "zh-tw"
			: "zh-cn";
	}

	if (Normalized === "pt-br") return "pt-br";

	return Normalized.split("-")[0] || "en";
};

/** Resolves the UI language from the configured locale, host environment candidates and fallback. */
export const ResolveLanguage = (
	Configured?: unknown,

	Environment?: LanguageEnvironment,

	Fallback?: unknown,
): string => {
	if (NonEmpty(Configured)) return NormalizeLanguage(Configured);

	const NLS = Environment?.VSCODE_NLS_CONFIG;

	if (NonEmpty(NLS)) {
		try {
			const Parsed = JSON.parse(NLS);

			for (const Key of ["resolvedLanguage", "userLocale", "locale"]) {
				const Value = Parsed?.[Key];

				if (NonEmpty(Value)) return NormalizeLanguage(Value);
			}
		} catch {
			/* swallow-policy: justified expected invalid NLS JSON fallback */
		}
	}

	for (const Key of ["VSLANG", "LC_ALL", "LC_MESSAGES", "LANG"] as const) {
		const Value = Environment?.[Key];

		if (NonEmpty(Value)) return NormalizeLanguage(Value);
	}

	if (NonEmpty(Fallback)) return NormalizeLanguage(Fallback);

	return "en";
};

export default ResolveLanguage;
