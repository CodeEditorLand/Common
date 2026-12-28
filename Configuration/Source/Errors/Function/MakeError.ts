/**
 * # Common/Configuration/Source/Errors/Function/MakeError.ts: builds a plain tagged error object.
 *
 * @module Common/Configuration/Errors/Function/MakeError
 */

import type Tagged from "../Type/Tagged.js";

/** Returns `{ type, ...extra }` as a plain tagged error object. */
export default <
	E extends string,

	R extends Record<string, unknown> = Record<string, unknown>,

>(
	type: E,

	extra?: R & { cause?: unknown },
): Tagged<E, R> =>
	({
		type,
		...extra,
	}) as Tagged<E, R>;
