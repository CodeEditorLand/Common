/**
 * # Common/TypeScript/Function/TraceMark.ts: the single `land:<Tag>:<Message>` performance-mark owner.
 *
 * @module Common/TypeScript/Function/TraceMark
 *
 * ## Contract
 *
 * - `Mark(Tag, Message)`: records `performance.mark("land:<Tag>:<Message>")`, ignoring hosts without `performance` and swallowing mark failures.
 * - Default export `TraceMark(Tag, Message)`: the debug-only variant; production bundles fold `__DEV__` to false and drop the mark, then delegate to `Mark`.
 * - `MUST` be the one owner imported by every Element (`@codeeditorland/common/Target/Function/TraceMark.js`); Element-local `performance.mark` copies for `land:*` tags are compatibility re-exports only (structured-options marks stay with their owner).
 * - Atom classification: `Mark` and `TraceMark` are side-effect atoms (performance marks); they return no Container row and own no state.
 *
 * ## Limits
 *
 * - Performance marks only; it records no diagnostics, telemetry or console output.
 */

/** Record one `land:<Tag>:<Message>` performance mark, ignoring failures. */
export const Mark = (Tag: string, Message: string): void => {
	try {
		performance.mark(`land:${Tag}:${Message}`);
	} catch {}
};

/** Record one `land:<Tag>:<Message>` performance mark in debug builds only, ignoring failures. */
export default (Tag: string, Message: string): void => {
	if (!(typeof __DEV__ !== "undefined" && __DEV__)) return;

	Mark(Tag, Message);
};

declare const __DEV__: boolean | undefined;
