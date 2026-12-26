/**
 * # Common/Configuration/Source/EffectSmol/Function/Timeout.ts: settles an `Async` with `Timeout` after `ms`.
 *
 * @module Common/Configuration/EffectSmol/Function/Timeout
 */

import Fail from "./Fail.js";

import type Async from "../Type/Async.js";

import type AsyncErr from "../Type/AsyncErr.js";

/**
 * Settle with `Timeout` when the operation does not finish within `ms`.
 *
 * A timeout settles the *returned* Async value. It does not stop the
 * underlying operation: promises are eager once created, so work already in
 * flight continues. Use `abortable` with a real `AbortSignal` when the
 * operation supports cancellation.
 */
export default async <T, E extends string>(
	a: Async<T, E>,

	ms: number,
): Async<T, E | "Timeout"> => {

	let timer: ReturnType<typeof setTimeout> | undefined;

	const timeout = new Promise<AsyncErr<"Timeout">>((resolve) => {
		timer = setTimeout(
			() => resolve(Fail("Timeout", `timed out after ${ms}ms`)),

			ms,
		);
	});

	const Race = Promise.race([a, timeout]) as Async<T, E | "Timeout">;

	try {
		return await Race;
	} finally {
		// The loser of the race must not keep the event loop alive, and a timer
		// that fires after the operation already resolved settles a promise
		// nobody awaits. Clear it on both paths.
		if (timer !== undefined) clearTimeout(timer);
	}
};
