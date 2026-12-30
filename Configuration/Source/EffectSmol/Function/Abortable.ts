/**
 * # Common/Configuration/Source/EffectSmol/Function/Abortable.ts: settles an `Async` with `Aborted` when an `AbortSignal` fires.
 *
 * @module Common/Configuration/EffectSmol/Function/Abortable
 */

import type Async from "../Type/Async.js";

import type AsyncErr from "../Type/AsyncErr.js";

import Fail from "./Fail.js";

/**
 * Settle with `Aborted` when `signal` fires.
 *
 * This is cancellation *of the wait*, not of the underlying work: a caller
 * that owns an operation supporting `AbortSignal` must pass the same signal
 * into it.
 */
export default async <T, E extends string>(
	a: Async<T, E>,

	signal: AbortSignal,
): Async<T, E | "Aborted"> => {

	if (signal.aborted)

		return Fail(
			"Aborted",

			"signal was already aborted",
		) as AsyncErr<"Aborted">;

	let OnAbort: (() => void) | undefined;

	const Aborted = new Promise<AsyncErr<"Aborted">>((resolve) => {
		OnAbort = () => resolve(Fail("Aborted", "signal aborted"));

		signal.addEventListener("abort", OnAbort, { once: true });
	});

	try {
		return (await Promise.race([a, Aborted])) as Async<T, E | "Aborted">;
	} finally {
		if (OnAbort !== undefined) signal.removeEventListener("abort", OnAbort);
	}
};
