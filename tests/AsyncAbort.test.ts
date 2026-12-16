/**
 * Async cancellation contract.
 *
 * A timeout settles the returned value; it does not stop work already in
 * flight. Cancellation of the wait is `abortable`, and cancelling the work
 * itself needs the same signal passed into the operation.
 */

import { describe, expect, it } from "vitest";

import { Async } from "../Configuration/Source/EffectSmol.js";

describe("Async.timeout", () => {
	it("settles with Timeout when the operation is slower", async () => {
		const Slow = Async.from(
			() =>
				new Promise<number>((resolve) =>
					setTimeout(() => resolve(1), 30),
				),
		);

		const Result = await Async.timeout(Slow, 5);

		expect(Result.ok).toBe(false);

		if (!Result.ok) expect(Result.error.type).toBe("Timeout");
	});

	it("does not stop the underlying operation", async () => {
		let Finished = false;

		const Slow = Async.from(async () => {
			await new Promise((resolve) => setTimeout(resolve, 30));

			Finished = true;

			return 1;
		});

		await Async.timeout(Slow, 5);

		expect(Finished).toBe(false);

		await new Promise((resolve) => setTimeout(resolve, 60));

		expect(Finished).toBe(true);
	});
});

describe("Async.abortable", () => {
	it("returns the operation result when the signal never fires", async () => {
		const Controller = new AbortController();

		const Result = await Async.abortable(
			Async.succeed(7),

			Controller.signal,
		);

		expect(Result).toEqual({ ok: true, value: 7 });
	});

	it("settles with Aborted when the signal fires while waiting", async () => {
		const Controller = new AbortController();

		const Slow = Async.from(
			() =>
				new Promise<number>((resolve) =>
					setTimeout(() => resolve(1), 50),
				),
		);

		const Pending = Async.abortable(Slow, Controller.signal);

		Controller.abort();

		const Result = await Pending;

		expect(Result.ok).toBe(false);

		if (!Result.ok) expect(Result.error.type).toBe("Aborted");
	});

	it("refuses an already-aborted signal without waiting", async () => {
		const Controller = new AbortController();

		Controller.abort();

		const Result = await Async.abortable(
			Async.succeed(7),

			Controller.signal,
		);

		expect(Result.ok).toBe(false);

		if (!Result.ok) expect(Result.error.type).toBe("Aborted");
	});
});
