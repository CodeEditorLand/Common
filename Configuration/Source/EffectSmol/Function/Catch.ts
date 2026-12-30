/**
 * # Common/Configuration/Source/EffectSmol/Function/Catch.ts: recovers from an `AsyncErr` value.
 *
 * @module Common/Configuration/EffectSmol/Function/Catch
 */

import type Async from "../Type/Async.js";

import type AsyncOk from "../Type/AsyncOk.js";

/** Calls `fn` with the error when `a` failed; an ok value passes through unchanged. */
export default async <T, E extends string>(
	a: Async<T, E>,

	fn: (error: { type: E; cause?: unknown }) => Async<T>,
): Async<T> => {

	const r = await a;

	if (!r.ok) return fn(r.error as { type: E; cause?: unknown });

	return r as AsyncOk<T>;
};
