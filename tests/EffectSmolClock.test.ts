/**
 * # Common/tests/EffectSmolClock.test.ts: deterministic clock tests for EffectSmol Sleep and Timeout.
 *
 * @module Common/tests/EffectSmolClock.test
 *
 * ## Contract
 *
 * - `Sleep(ms, Clock)` settles only when the injected manual clock advances to the delay.
 * - `Timeout(Operation, ms, Clock)` settles as a `Timeout` failure when the manual clock crosses the deadline, and cancels its timer when the operation completes first.
 * - A backward wall-clock jump does not move the monotonic timer deadline.
 * - `MUST` fail on any violation; no silent skip.
 *
 * ## Limits
 *
 * - Manual clocks only; no host timer or real sleep is used.
 */

import { describe, expect, it } from "vitest";

import Sleep from "../Configuration/Source/EffectSmol/Function/Sleep.js";

import Timeout from "../Configuration/Source/EffectSmol/Function/Timeout.js";

import { CreateManualClock } from "../TypeScript/Function/Clock.js";

describe("EffectSmol timers on the injected clock", () => {
	it("Sleep settles only when the manual clock advances to the delay", async () => {
		const Clock = CreateManualClock(0);

		let Settled = false;

		const Waiting = Sleep(25, Clock).then(() => {
			Settled = true;
		});

		await Promise.resolve();

		expect(Settled).toBe(false);

		expect(Clock.PendingTimers()).toBe(1);

		Clock.Advance(24);

		await Promise.resolve();

		expect(Settled).toBe(false);

		// Wall time moving backwards must not move the monotonic timer deadline.
		Clock.SetWallMillis(0);

		Clock.Advance(1);

		await Waiting;

		expect(Settled).toBe(true);

		expect(Clock.PendingTimers()).toBe(0);
	});

	it("Timeout resolves as a Timeout failure when the manual clock crosses the deadline", async () => {
		const Clock = CreateManualClock(0);

		const Never = new Promise<never>(() => {});

		const Pending = Timeout(Never, 50, Clock);

		Clock.Advance(49);

		await Promise.resolve();

		expect(Clock.PendingTimers()).toBe(1);

		Clock.Advance(1);

		await expect(Pending).resolves.toEqual({
			error: { cause: "timed out after 50ms", type: "Timeout" },

			ok: false,
		});

		expect(Clock.PendingTimers()).toBe(0);
	});

	it("Timeout cancels its clock timer when the operation completes first", async () => {
		const Clock = CreateManualClock(0);

		const Result = await Timeout(
			Promise.resolve({ ok: true as const, value: 7 }),

			100,

			Clock,
		);

		expect(Result).toEqual({ ok: true, value: 7 });

		expect(Clock.PendingTimers()).toBe(0);
	});
});
