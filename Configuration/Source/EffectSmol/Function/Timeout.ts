/**
 * # Common/Configuration/Source/EffectSmol/Function/Timeout.ts: settles an `Async` with `Timeout` after `ms` on the injected `Clock`.
 *
 * @module Common/Configuration/EffectSmol/Function/Timeout
 */

import {
	ScheduleTimeout,
	SystemClock,
	type Clock,
	type Timer,
} from "../../../../TypeScript/Function/Clock.js";

import type Async from "../Type/Async.js";

import type AsyncErr from "../Type/AsyncErr.js";

import Fail from "./Fail.js";

/**
 * Settle with `Timeout` when the operation does not finish within `ms`.
 *
 * A timeout settles the *returned* Async value. It does not stop the
 * underlying operation: promises are eager once created, so work already in
 * flight continues. Use `abortable` with a real `AbortSignal` when the
 * operation supports cancellation.
 *
 * The deadline is scheduled through the shared `Clock` owner (third argument,
 * default `SystemClock`); a test injects `CreateManualClock` and advances it
 * instead of sleeping on the host timer.
 */
export default async <T, E extends string>(
	a: Async<T, E>,

	ms: number,

	Clock: Clock = SystemClock,
): Async<T, E | "Timeout"> => {

	let timer: Timer | undefined;

	let Settled = false;

	const timeout = new Promise<AsyncErr<"Timeout">>((resolve) => {
		timer = ScheduleTimeout(
			Clock,

			() => {
				if (Settled) return;

				resolve(Fail("Timeout", `timed out after ${ms}ms`));
			},

			ms,
		);

		if (!timer.IsActive()) {
			Settled = true;

			resolve(Fail("Timeout", `timed out after ${ms}ms`));
		}
	});

	const Race = Promise.race([a, timeout]) as Async<T, E | "Timeout">;

	try {
		return await Race;
	} finally {
		Settled = true;

		// The loser of the race must not keep the event loop alive, and a timer
		// that fires after the operation already resolved settles a promise
		// nobody awaits. Clear it on both paths.
		timer?.Cancel();
	}
};
