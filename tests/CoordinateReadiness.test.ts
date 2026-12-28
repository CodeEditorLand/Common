/**
 * # Common/tests/CoordinateReadiness.test.ts: deterministic event-order tests for the shared readiness gate, wait and sequencer.
 *
 * @module Common/tests/CoordinateReadiness.test
 *
 * ## Contract
 *
 * - `CreateReadinessGate` queues work until an event observes readiness, drains FIFO on a delayed/reordered event, ignores duplicate events, retains a `false` apply, isolates a throw and releases listeners when empty or disposed.
 * - `WaitForReadiness` resolves on the first event that observes a defined value, ignores duplicate events, settles `undefined` on timeout or `AbortSignal`, and removes every listener and timer.
 * - `CreateEventSequencer` delivers frames strictly in ascending sequence order: out-of-order frames are buffered, duplicate or late frames are dropped, cancellation clears the buffer and detaches listeners.
 * - `MUST` fail on any violation; no silent skip.
 *
 * ## Limits
 *
 * - Uses a local fake event target and fake timers; no browser event loop or real network transport is exercised.
 */

import { afterEach, describe, expect, it, vi } from "vitest";

import {
	CreateEventSequencer,
	CreateReadinessGate,
	WaitForReadiness,
} from "../TypeScript/Function/CoordinateReadiness.js";

type FakeTarget = {

	addEventListener: (
		Type: string,

		Handler: (Event?: any) => void,

		Options?: { once?: boolean },
	) => void;

	removeEventListener: (Type: string, Handler: (Event?: any) => void) => void;

	Dispatch: (Type: string, Event?: unknown) => void;

	Count: (Type: string) => number;
};

/** Create one deterministic event target with observable listener counts. */
const CreateFakeTarget = (): FakeTarget => {

	const Listeners = new Map<string, Set<(Event?: any) => void>>();

	return {
		addEventListener(Type, Handler) {
			let Bucket = Listeners.get(Type);

			if (!Bucket) {
				Bucket = new Set();

				Listeners.set(Type, Bucket);
			}

			Bucket.add(Handler);
		},

		removeEventListener(Type, Handler) {
			Listeners.get(Type)?.delete(Handler);
		},

		Dispatch(Type, Event) {
			for (const Handler of [...(Listeners.get(Type) ?? [])]) {
				Handler(Event);
			}
		},

		Count(Type) {
			return Listeners.get(Type)?.size ?? 0;
		},
	};
};

afterEach(() => {
	vi.useRealTimers();
});

describe("shared readiness gate", () => {
	it("queues work until a delayed event observes readiness and ignores duplicate events", () => {
		const Target = CreateFakeTarget();

		let Ready = false;

		const Order: string[] = [];

		const Gate = CreateReadinessGate<{ Ready: boolean }>({
			Events: ["workbench-ready", "services-ready"],

			IsReady: (Context) => Context?.Ready === true,

			Read: () => (Ready ? { Ready: true } : {}),

			Target,
		});

		Gate.WhenReady(() => {
			Order.push("one");
		});

		Gate.WhenReady(() => {
			Order.push("two");
		});

		expect(Gate.PendingCount()).toBe(2);

		expect(Target.Count("workbench-ready")).toBe(1);

		expect(Target.Count("services-ready")).toBe(1);

		// Reordered: workbench-ready arrives before the services exist.
		Target.Dispatch("workbench-ready");

		expect(Order).toEqual([]);

		expect(Gate.PendingCount()).toBe(2);

		Ready = true;

		// A later event (even a duplicate of the early one) re-evaluates the
		// live predicate and drains the queue exactly once.
		Target.Dispatch("workbench-ready");

		expect(Order).toEqual(["one", "two"]);

		expect(Gate.PendingCount()).toBe(0);

		expect(Target.Count("workbench-ready")).toBe(0);

		expect(Target.Count("services-ready")).toBe(0);

		// Late duplicate after the queue drained must not re-run anything.
		Target.Dispatch("services-ready");

		expect(Order).toEqual(["one", "two"]);

		Gate.Dispose();
	});

	it("cancels one key, drops pending work on dispose and ignores late events", () => {
		const Target = CreateFakeTarget();

		const Applied: string[] = [];

		const Gate = CreateReadinessGate<{ Ready: boolean }>({
			Events: ["ready"],

			IsReady: () => false,

			Read: () => ({ Ready: false }),

			Target,
		});

		Gate.WhenReady(() => {
			Applied.push("a");
		}, "a");

		Gate.WhenReady(() => {
			Applied.push("b");
		}, "b");

		Gate.Cancel("a");

		expect(Gate.PendingCount()).toBe(1);

		expect(Gate.Stats()).toMatchObject({ Cancelled: 1, Pending: 1 });

		Target.Dispatch("ready");

		expect(Applied).toEqual([]);

		Gate.Dispose();

		expect(Gate.PendingCount()).toBe(0);

		expect(Target.Count("ready")).toBe(0);

		expect(Gate.Stats()).toMatchObject({ Cancelled: 2, Pending: 0 });

		Target.Dispatch("ready");

		Gate.WhenReady(() => {
			Applied.push("late");
		});

		expect(Applied).toEqual([]);

		expect(Gate.Stats().Enqueued).toBe(2);
	});

	it("retains a false apply, isolates a throw and drops both on the next event", () => {
		const Target = CreateFakeTarget();

		let Attempts = 0;

		const Gate = CreateReadinessGate<{ Ready: boolean }>({
			Events: ["ready"],

			Read: () => ({ Ready: true }),

			Target,
		});

		Gate.WhenReady(() => {
			Attempts += 1;

			return false;
		});

		expect(Attempts).toBe(1);

		expect(Gate.PendingCount()).toBe(1);

		Target.Dispatch("ready");

		expect(Attempts).toBe(2);

		expect(Gate.PendingCount()).toBe(1);

		Gate.WhenReady(() => {
			throw new Error("rejected");
		});

		Target.Dispatch("ready");

		expect(Attempts).toBe(3);

		expect(Gate.PendingCount()).toBe(1);

		expect(Gate.Stats()).toMatchObject({ Failed: 1, Retained: 3 });

		Gate.Dispose();
	});

	it("creates no timer by default and runs only an explicit bounded fallback", () => {
		vi.useFakeTimers();

		const Target = CreateFakeTarget();

		const EventOnly = CreateReadinessGate<{ Ready: boolean }>({
			Events: ["ready"],

			IsReady: () => false,

			Read: () => ({ Ready: false }),

			Target,
		});

		EventOnly.WhenReady(() => {});

		expect(vi.getTimerCount()).toBe(0);

		vi.advanceTimersByTime(10_000);

		expect(EventOnly.Stats().PollAttempts).toBe(0);

		EventOnly.Dispose();

		const Fallback = CreateReadinessGate<{ Ready: boolean }>({
			Events: ["ready"],

			FallbackIntervalMs: 50,

			IsReady: () => false,

			MaxFallbackChecks: 2,

			Read: () => ({ Ready: false }),

			Target,
		});

		Fallback.WhenReady(() => {});

		vi.advanceTimersByTime(1000);

		expect(Fallback.Stats().PollAttempts).toBe(3);

		Fallback.Dispose();

		expect(vi.getTimerCount()).toBe(0);
	});
});

describe("shared readiness wait", () => {
	it("resolves once on the first event that observes a defined value and detaches listeners", async () => {
		vi.useFakeTimers();

		const Target = CreateFakeTarget();

		let Value: string | undefined;

		const Pending = WaitForReadiness<{ Value?: string }, string>({
			Events: ["workbench-ready", "services-ready"],

			Read: () => ({ Value }),

			Resolve: (Context) => Context?.Value,

			Target,

			TimeoutMs: 1000,
		});

		// Duplicate events before readiness must not settle or drop listeners.
		Target.Dispatch("workbench-ready");

		Target.Dispatch("services-ready");

		expect(Target.Count("workbench-ready")).toBe(1);

		expect(Target.Count("services-ready")).toBe(1);

		Value = "ready";

		Target.Dispatch("services-ready");

		// Duplicate after settlement is ignored.
		Target.Dispatch("services-ready");

		expect(await Pending).toBe("ready");

		expect(Target.Count("workbench-ready")).toBe(0);

		expect(Target.Count("services-ready")).toBe(0);

		expect(vi.getTimerCount()).toBe(0);
	});

	it("handles reordered events: an early workbench-ready does not resolve before services-ready", async () => {
		vi.useFakeTimers();

		const Target = CreateFakeTarget();

		let Ready = false;

		let Settled = false;

		const Pending = WaitForReadiness<{ Ready: boolean }, string>({
			Events: ["workbench-ready", "services-ready"],

			Read: () => ({ Ready }),

			Resolve: (Context) => (Context?.Ready ? "services" : undefined),

			Target,

			TimeoutMs: 1000,
		});

		void Pending.then(() => {
			Settled = true;
		});

		Target.Dispatch("workbench-ready");

		await Promise.resolve();

		expect(Settled).toBe(false);

		Ready = true;

		Target.Dispatch("services-ready");

		expect(await Pending).toBe("services");

		expect(Settled).toBe(true);

		expect(Target.Count("workbench-ready")).toBe(0);

		expect(Target.Count("services-ready")).toBe(0);
	});

	it("settles undefined on abort, removes listeners and ignores late events", async () => {
		vi.useFakeTimers();

		const Target = CreateFakeTarget();

		const Controller = new AbortController();

		const Pending = WaitForReadiness<Record<string, never>, string>({
			Events: ["ready"],

			Read: () => ({}),

			Resolve: () => undefined,

			Signal: Controller.signal,

			Target,

			TimeoutMs: 1000,
		});

		expect(Target.Count("ready")).toBe(1);

		Controller.abort();

		expect(await Pending).toBeUndefined();

		expect(Target.Count("ready")).toBe(0);

		expect(vi.getTimerCount()).toBe(0);

		Target.Dispatch("ready");

		expect(await Pending).toBeUndefined();
	});

	it("settles undefined on timeout and releases its listener and timer", async () => {
		vi.useFakeTimers();

		const Target = CreateFakeTarget();

		const Pending = WaitForReadiness<Record<string, never>, string>({
			Events: ["ready"],

			Read: () => ({}),

			Resolve: () => undefined,

			Target,

			TimeoutMs: 100,
		});

		vi.advanceTimersByTime(100);

		expect(await Pending).toBeUndefined();

		expect(Target.Count("ready")).toBe(0);

		expect(vi.getTimerCount()).toBe(0);
	});

	it("returns an immediately defined value without attaching listeners", async () => {
		const Target = CreateFakeTarget();

		const Ready = await WaitForReadiness<{ Value: string }, string>({
			Events: ["ready"],

			Read: () => ({ Value: "now" }),

			Resolve: (Context) => Context?.Value,

			Target,
		});

		expect(Ready).toBe("now");

		expect(Target.Count("ready")).toBe(0);
	});
});

describe("shared ordered event sequencer", () => {
	it("buffers out-of-order frames, delivers contiguous order and drops duplicate frames", () => {
		const Target = CreateFakeTarget();

		const Delivered: string[] = [];

		const Sequencer = CreateEventSequencer<string>({
			Deliver: (Frame, Sequence) => {
				Delivered.push(`${Sequence}:${Frame}`);
			},

			Events: ["frame"],

			ReadFrame: (Event: any) => Event?.Frame,

			ReadSequence: (Event: any) => Event?.Sequence,

			Target,
		});

		Target.Dispatch("frame", { Frame: "two", Sequence: 2 });

		// Duplicate of a buffered frame must not replace the first copy.
		Target.Dispatch("frame", { Frame: "two-duplicate", Sequence: 2 });

		expect(Delivered).toEqual([]);

		expect(Sequencer.BufferedCount()).toBe(1);

		expect(Sequencer.Stats().Duplicate).toBe(1);

		// Delayed predecessor arrives: only it can be delivered so far.
		Target.Dispatch("frame", { Frame: "zero", Sequence: 0 });

		expect(Delivered).toEqual(["0:zero"]);

		expect(Sequencer.BufferedCount()).toBe(1);

		// Missing sequence 1 arrives: buffered 2 drains right behind it.
		Target.Dispatch("frame", { Frame: "one", Sequence: 1 });

		expect(Delivered).toEqual(["0:zero", "1:one", "2:two"]);

		expect(Sequencer.BufferedCount()).toBe(0);

		// Late duplicate of an already delivered frame is dropped.
		Target.Dispatch("frame", { Frame: "one-late", Sequence: 1 });

		expect(Delivered).toEqual(["0:zero", "1:one", "2:two"]);

		expect(Sequencer.Stats()).toMatchObject({
			Buffered: 0,
			Delivered: 3,
			Duplicate: 2,
			Failed: 0,
		});

		Sequencer.Cancel();

		expect(Target.Count("frame")).toBe(0);

		// Cancellation is final: late frames are ignored.
		Target.Dispatch("frame", { Frame: "three", Sequence: 3 });

		expect(Delivered).toEqual(["0:zero", "1:one", "2:two"]);

		expect(Sequencer.Stats().Cancelled).toBe(0);
	});

	it("clears buffered frames on cancel and ignores late predecessors", () => {
		const Target = CreateFakeTarget();

		const Delivered: string[] = [];

		const Sequencer = CreateEventSequencer<string>({
			Deliver: (Frame, Sequence) => {
				Delivered.push(`${Sequence}:${Frame}`);
			},

			Events: ["frame"],

			ReadFrame: (Event: any) => Event?.Frame,

			ReadSequence: (Event: any) => Event?.Sequence,

			Target,
		});

		Target.Dispatch("frame", { Frame: "two", Sequence: 2 });

		Target.Dispatch("frame", { Frame: "zero", Sequence: 0 });

		expect(Delivered).toEqual(["0:zero"]);

		expect(Sequencer.BufferedCount()).toBe(1);

		Sequencer.Cancel();

		expect(Sequencer.BufferedCount()).toBe(0);

		expect(Target.Count("frame")).toBe(0);

		expect(Sequencer.Stats()).toMatchObject({ Cancelled: 1, Delivered: 1 });

		// Late predecessor after cancel must not deliver the discarded frame.
		Target.Dispatch("frame", { Frame: "one", Sequence: 1 });

		expect(Delivered).toEqual(["0:zero"]);

		expect(Sequencer.ExpectedSequence()).toBe(1);
	});

	it("bounds the reorder buffer with DropOldest and keeps the sequence advancing after a throw", () => {
		const Target = CreateFakeTarget();

		const Delivered: number[] = [];

		const Sequencer = CreateEventSequencer<number>({
			Deliver: (Frame, Sequence) => {
				if (Frame === 1) throw new Error("receiver failed");

				Delivered.push(Frame);
			},

			Events: ["frame"],

			MaxBuffered: 2,

			Overflow: "DropOldest",

			ReadFrame: (Event: any) => Event?.Frame,

			ReadSequence: (Event: any) => Event?.Sequence,

			Target,
		});

		Target.Dispatch("frame", { Frame: 3, Sequence: 3 });

		Target.Dispatch("frame", { Frame: 4, Sequence: 4 });

		Target.Dispatch("frame", { Frame: 5, Sequence: 5 });

		expect(Sequencer.Stats()).toMatchObject({ Buffered: 2, Dropped: 1 });

		for (const Sequence of [0, 1, 2]) {
			Target.Dispatch("frame", { Frame: Sequence, Sequence });
		}

		expect(Delivered).toEqual([0, 2, 4, 5]);

		expect(Sequencer.Stats()).toMatchObject({
			Buffered: 0,
			Delivered: 4,
			Failed: 1,
		});

		expect(Sequencer.ExpectedSequence()).toBe(6);

		Sequencer.Dispose();
	});
});
