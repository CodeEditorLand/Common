/**
 * # Common/tests/Clock.test.ts: deterministic contract tests for the injectable clock, timers, debounce, sleep/timeout/retry and formatting.
 *
 * @module Common/tests/Clock.test
 *
 * ## Contract
 *
 * - `CreateManualClock` advances wall time and monotonic uptime together, `SetWallMillis` moves wall time only, and due timeouts/intervals fire in order with cancellation.
 * - `Timer.Unreference()` marks a scheduled timer unreferenced without cancelling it.
 * - `Sleep`, `WithTimeout` and `Retry` settle through the injected clock and abort signals without sleeping on the host clock.
 * - `CreateDebounce` coalesces to the latest arguments, restarts the delay, and honours `Flush`, `Cancel` and `Dispose`.
 * - `FormatUTCMillis`, `FormatLocalMillis`, `FormatOffset` and `LocalOffsetMinutes` render canonical UTC and fixed-offset timestamps.
 * - Readiness and diagnostics accept the clock by dependency injection: fallback checks, waits and diagnostic timestamps are driven by the manual clock.
 * - `MUST` fail on any violation; no silent skip.
 *
 * ## Limits
 *
 * - Uses manual clocks and local fake event targets; only the system clock sanity checks touch the host clock.
 */

import { afterEach, describe, expect, it } from "vitest";

import {
	CreateDebounce,
	CreateManualClock,
	CreateSystemClock,
	FormatLocalMillis,
	FormatOffset,
	FormatSystemLocalMillis,
	FormatUTCMillis,
	LocalOffsetMinutes,
	Retry,
	ScheduleInterval,
	ScheduleTimeout,
	Sleep,
	WithTimeout,
} from "../TypeScript/Function/Clock.js";

import {
	CreateReadinessGate,
	WaitForReadiness,
} from "../TypeScript/Function/CoordinateReadiness.js";

import {
	CancelCommand,
	EmitCancel,
} from "../TypeScript/Function/EmitCancel.js";

import RecordDiagnostic, {
	DiagnosticEvent,
	ReadDiagnostic,
	ResetDiagnostic,
	SetDiagnosticClock,
	SetDiagnosticSink,
} from "../TypeScript/Function/RecordDiagnostic.js";

type FakeTarget = {

	addEventListener: (
		Type: string,

		Handler: () => void,

		Options?: { once?: boolean },
	) => void;

	removeEventListener: (Type: string, Handler: () => void) => void;

	Dispatch: (Type: string) => void;

	Count: (Type: string) => number;
};

/** Create one deterministic event target with observable listener counts. */
const CreateFakeTarget = (): FakeTarget => {

	const Listeners = new Map<string, Set<() => void>>();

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

		Dispatch(Type) {
			for (const Handler of [...(Listeners.get(Type) ?? [])]) {
				Handler();
			}
		},

		Count(Type) {
			return Listeners.get(Type)?.size ?? 0;
		},
	};
};

/** Let pending promise continuations run until the next manual clock interaction. */
const Flush = async (): Promise<void> => {

	for (let Index = 0; Index < 8; Index += 1) await Promise.resolve();
};

afterEach(() => {
	SetDiagnosticClock(undefined);

	SetDiagnosticSink(undefined);

	ResetDiagnostic();
});

describe("manual clock", () => {
	it("separates wall time from monotonic uptime across backward wall jumps", () => {
		const Clock = CreateManualClock(1_700_000_000_000);

		expect(Clock.WallMillis()).toBe(1_700_000_000_000);

		expect(Clock.Uptime()).toBe(0);

		expect(Clock.SupportsTimers()).toBe(true);

		Clock.Advance(250);

		expect(Clock.WallMillis()).toBe(1_700_000_000_250);

		expect(Clock.Uptime()).toBe(250);

		Clock.SetWallMillis(1_000);

		expect(Clock.WallMillis()).toBe(1_000);

		expect(Clock.Uptime()).toBe(250);

		Clock.Advance(750);

		expect(Clock.WallMillis()).toBe(1_750);

		expect(Clock.Uptime()).toBe(1_000);
	});

	it("schedules cancellable timeouts and fires each exactly once", () => {
		const Clock = CreateManualClock(0);

		let Fired = 0;

		const First = ScheduleTimeout(
			Clock,

			() => {
				Fired += 1;
			},

			100,
		);

		expect(First.IsActive()).toBe(true);

		expect(Clock.PendingTimers()).toBe(1);

		expect(First.Cancel()).toBe(true);

		expect(First.Cancel()).toBe(false);

		expect(First.IsActive()).toBe(false);

		expect(Clock.PendingTimers()).toBe(0);

		Clock.Advance(200);

		expect(Fired).toBe(0);

		const Second = ScheduleTimeout(
			Clock,

			() => {
				Fired += 1;
			},

			100,
		);

		Clock.Advance(99);

		expect(Fired).toBe(0);

		Clock.Advance(1);

		expect(Fired).toBe(1);

		expect(Second.IsActive()).toBe(false);

		expect(Second.Cancel()).toBe(false);

		expect(Clock.PendingTimers()).toBe(0);
	});

	it("reschedules intervals and stops them on cancel", () => {
		const Clock = CreateManualClock(0);

		let Ticks = 0;

		const Interval = ScheduleInterval(
			Clock,

			() => {
				Ticks += 1;
			},

			50,
		);

		Clock.Advance(120);

		expect(Ticks).toBe(2);

		expect(Clock.Uptime()).toBe(120);

		expect(Interval.Cancel()).toBe(true);

		expect(Interval.Cancel()).toBe(false);

		Clock.Advance(200);

		expect(Ticks).toBe(2);

		expect(Clock.PendingTimers()).toBe(0);
	});

	it("marks scheduled timers unreferenced without cancelling them", () => {
		const Clock = CreateManualClock(0);

		let Fired = 0;

		const Timeout = ScheduleTimeout(
			Clock,

			() => {
				Fired += 1;
			},

			25,
		);

		Timeout.Unreference();

		expect(Timeout.IsActive()).toBe(true);

		expect(Clock.PendingTimers()).toBe(1);

		Clock.Advance(25);

		expect(Fired).toBe(1);

		const Interval = ScheduleInterval(
			Clock,

			() => {
				Fired += 1;
			},

			10,
		);

		Interval.Unreference();

		expect(Interval.IsActive()).toBe(true);

		Clock.Advance(10);

		expect(Fired).toBe(2);

		Interval.Cancel();
	});

	it("exposes a monotonic system clock with real wall time", () => {
		const Clock = CreateSystemClock();

		expect(Clock.SupportsTimers()).toBe(true);

		expect(Clock.WallMillis()).toBeGreaterThan(0);

		const Before = Clock.Uptime();

		expect(Clock.Uptime()).toBeGreaterThanOrEqual(Before);
	});
});

describe("sleep, timeout and retry", () => {
	it("resolves elapsed, cancelled and immediate sleeps through the injected clock", async () => {
		const Clock = CreateManualClock(0);

		const Elapsed = Sleep(Clock, 100);

		expect(Clock.PendingTimers()).toBe(1);

		Clock.Advance(99);

		let Settled = false;

		void Elapsed.then(() => {
			Settled = true;
		});

		await Flush();

		expect(Settled).toBe(false);

		Clock.Advance(1);

		await expect(Elapsed).resolves.toBe("Elapsed");

		expect(Clock.PendingTimers()).toBe(0);

		const Controller = new AbortController();

		const Cancelled = Sleep(Clock, 10_000, Controller.signal);

		expect(Clock.PendingTimers()).toBe(1);

		Controller.abort();

		await expect(Cancelled).resolves.toBe("Cancelled");

		expect(Clock.PendingTimers()).toBe(0);

		const Already = new AbortController();

		Already.abort();

		await expect(Sleep(Clock, 10, Already.signal)).resolves.toBe(
			"Cancelled",
		);

		await expect(Sleep(Clock, 0)).resolves.toBe("Elapsed");

		await expect(Sleep(Clock, -5)).resolves.toBe("Elapsed");
	});

	it("times out a pending operation and cleans its timer", async () => {
		const Clock = CreateManualClock(0);

		const Timed = WithTimeout(Clock, new Promise<string>(() => {}), 100);

		expect(Clock.PendingTimers()).toBe(1);

		Clock.Advance(100);

		await expect(Timed).resolves.toEqual({ Kind: "TimedOut" });

		expect(Clock.PendingTimers()).toBe(0);
	});

	it("completes, cancels and rejects timeout races correctly", async () => {
		const Clock = CreateManualClock(0);

		await expect(
			WithTimeout(Clock, Promise.resolve("value"), 100),
		).resolves.toEqual({ Kind: "Completed", Value: "value" });

		expect(Clock.PendingTimers()).toBe(0);

		const Controller = new AbortController();

		const Cancelled = WithTimeout(
			Clock,

			new Promise<number>(() => {}),

			100,

			Controller.signal,
		);

		Controller.abort();

		await expect(Cancelled).resolves.toEqual({ Kind: "Cancelled" });

		expect(Clock.PendingTimers()).toBe(0);

		await expect(
			WithTimeout(
				Clock,

				Promise.reject(new Error("operation failed")),

				100,
			),
		).rejects.toThrow("operation failed");

		expect(Clock.PendingTimers()).toBe(0);
	});

	it("retries with clock-driven delays until success or exhaustion", async () => {
		const Clock = CreateManualClock(0);

		let Calls = 0;

		const Attempt = Retry(
			Clock,

			async () => {
				Calls += 1;

				if (Calls < 3) throw new Error("not yet");

				return "done";
			},

			{ Attempts: 3, DelayMs: (Failed) => Failed * 100 },
		);

		await Flush();

		expect(Calls).toBe(1);

		expect(Clock.PendingTimers()).toBe(1);

		Clock.Advance(100);

		await Flush();

		expect(Calls).toBe(2);

		expect(Clock.PendingTimers()).toBe(1);

		Clock.Advance(200);

		await expect(Attempt).resolves.toEqual({
			Attempts: 3,
			Kind: "Completed",
			Value: "done",
		});

		expect(Clock.PendingTimers()).toBe(0);

		await expect(
			Retry(
				Clock,

				async () => {
					throw new Error("permanent");
				},

				{ Attempts: 1, DelayMs: 10 },
			),
		).resolves.toMatchObject({ Attempts: 1, Kind: "Failed" });

		const Controller = new AbortController();

		const Waiting = Retry(
			Clock,

			async () => {
				throw new Error("again");
			},

			{ Attempts: 3, DelayMs: 500, Signal: Controller.signal },
		);

		await Flush();

		Controller.abort();

		await expect(Waiting).resolves.toEqual({
			Attempts: 1,
			Kind: "Cancelled",
		});

		expect(Clock.PendingTimers()).toBe(0);
	});
});

describe("debounce", () => {
	it("delivers only the latest arguments after the delay and supports flush, cancel and dispose", () => {
		const Clock = CreateManualClock(0);

		const Delivered: string[] = [];

		const Debounced = CreateDebounce<[string]>(
			Clock,

			(Value) => {
				Delivered.push(Value);
			},

			100,
		);

		Debounced.Trigger("a");

		Clock.Advance(60);

		Debounced.Trigger("b");

		Clock.Advance(60);

		expect(Delivered).toEqual([]);

		Clock.Advance(40);

		expect(Delivered).toEqual(["b"]);

		expect(Debounced.IsPending()).toBe(false);

		expect(Clock.PendingTimers()).toBe(0);

		Debounced.Trigger("c");

		expect(Debounced.Cancel()).toBe(true);

		expect(Debounced.Cancel()).toBe(false);

		Clock.Advance(200);

		expect(Delivered).toEqual(["b"]);

		Debounced.Trigger("d");

		expect(Debounced.Flush()).toBe(true);

		expect(Debounced.Flush()).toBe(false);

		expect(Delivered).toEqual(["b", "d"]);

		expect(Clock.PendingTimers()).toBe(0);

		Debounced.Trigger("e");

		Debounced.Dispose();

		expect(Debounced.IsPending()).toBe(false);

		expect(Clock.PendingTimers()).toBe(0);

		Debounced.Trigger("f");

		Clock.Advance(500);

		expect(Delivered).toEqual(["b", "d"]);

		expect(Debounced.Flush()).toBe(false);
	});
});

describe("timestamp formatting", () => {
	it("renders canonical UTC and fixed-offset local timestamps", () => {
		expect(FormatUTCMillis(0)).toBe("1970-01-01T00:00:00.000Z");

		expect(FormatUTCMillis(1_700_000_000_000)).toBe(
			"2023-11-14T22:13:20.000Z",
		);

		expect(FormatLocalMillis(1_700_000_000_000, 120)).toBe(
			"2023-11-15T00:13:20.000+02:00",
		);

		expect(FormatLocalMillis(1_700_000_000_000, -300)).toBe(
			"2023-11-14T17:13:20.000-05:00",
		);

		expect(FormatLocalMillis(0, 0)).toBe("1970-01-01T00:00:00.000+00:00");

		expect(FormatLocalMillis(0, -60)).toBe("1969-12-31T23:00:00.000-01:00");

		expect(FormatUTCMillis(1_709_164_800_000)).toBe(
			"2024-02-29T00:00:00.000Z",
		);

		expect(FormatOffset(330)).toBe("+05:30");

		expect(FormatOffset(-300)).toBe("-05:00");
	});

	it("formats the host local offset consistently with LocalOffsetMinutes", () => {
		const Millis = 1_700_000_000_000;

		const Offset = LocalOffsetMinutes(Millis);

		expect(Number.isInteger(Offset)).toBe(true);

		expect(Offset).toBeGreaterThanOrEqual(-840);

		expect(Offset).toBeLessThanOrEqual(840);

		expect(FormatSystemLocalMillis(Millis)).toBe(
			FormatLocalMillis(Millis, Offset),
		);
	});
});

describe("dependency-injected readiness and diagnostics", () => {
	it("drives readiness fallback checks and wait timeout from the injected clock", async () => {
		const Clock = CreateManualClock(0);

		const Target = CreateFakeTarget();

		let Ready = false;

		const Gate = CreateReadinessGate<{ Ready: boolean }>({
			Clock,
			Events: ["ready"],
			FallbackIntervalMs: 100,
			IsReady: (Context) => Context?.Ready === true,
			MaxFallbackChecks: 2,
			Read: () => ({ Ready }),
			Target,
		});

		let Applied = 0;

		Gate.WhenReady(() => {
			Applied += 1;
		});

		expect(Clock.PendingTimers()).toBe(1);

		Clock.Advance(100);

		expect(Gate.Stats().PollAttempts).toBe(1);

		expect(Applied).toBe(0);

		Ready = true;

		Clock.Advance(100);

		expect(Applied).toBe(1);

		expect(Gate.PendingCount()).toBe(0);

		expect(Clock.PendingTimers()).toBe(0);

		expect(Target.Count("ready")).toBe(0);

		const WaitClock = CreateManualClock(0);

		const Wait = WaitForReadiness<{ Ready: boolean }, string>({
			Clock: WaitClock,
			Events: ["ready"],
			Read: () => ({ Ready: false }),
			Resolve: () => undefined,
			Target: CreateFakeTarget(),
			TimeoutMs: 500,
		});

		expect(WaitClock.PendingTimers()).toBe(1);

		const Observed = Wait.then((Value) => ({ Done: true, Value }));

		WaitClock.Advance(499);

		let Done = false;

		void Observed.then(() => {
			Done = true;
		});

		await Flush();

		expect(Done).toBe(false);

		WaitClock.Advance(1);

		await expect(Observed).resolves.toEqual({
			Done: true,
			Value: undefined,
		});

		expect(WaitClock.PendingTimers()).toBe(0);
	});

	it("stamps cancel envelopes from the injected clock", () => {
		const Clock = CreateManualClock(1_234);

		let Captured:
			{ Command: string; Args?: Record<string, any> } | undefined;

		const Invoke = (Command: string, Args?: Record<string, unknown>) => {
			Captured = { Args: Args as Record<string, any>, Command };

			return Promise.resolve();
		};

		EmitCancel(Invoke, "wind", "corr-1", "stop", Clock);

		expect(Captured?.Command).toBe(CancelCommand);

		expect(Captured?.Args?.message.timestamp).toBe(1_234);

		Clock.Advance(50);

		EmitCancel(Invoke, "sky", "corr-2", "stop", Clock);

		expect(Captured?.Args?.message.timestamp).toBe(1_284);
	});

	it("stamps diagnostic records from the injected clock", () => {
		ResetDiagnostic();

		SetDiagnosticSink(() => {});

		const Clock = CreateManualClock(1_700_000_000_123);

		SetDiagnosticClock(Clock);

		expect(
			RecordDiagnostic(
				DiagnosticEvent.MistRequestTimeout,

				"timed out",
			).TimestampMillis,
		).toBe(1_700_000_000_123);

		Clock.Advance(77);

		expect(
			RecordDiagnostic(
				DiagnosticEvent.MistRequestTimeout,

				"timed out again",
			).TimestampMillis,
		).toBe(1_700_000_000_200);

		expect(
			ReadDiagnostic().Recent.map((Record) => Record.TimestampMillis),
		).toEqual([
			1_700_000_000_123,

			1_700_000_000_200,
		]);
	});
});
