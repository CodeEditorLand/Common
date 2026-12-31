/**
 * # Common/TypeScript/Function/Clock.ts: injectable clock, cancellable timers/debounce/sleep/retry, timeout and local timestamp formatting.
 *
 * @module Function/Clock
 *
 * ## Contract
 *
 * - `Clock` separates wall-clock readings (`WallMillis`, which may jump when the host adjusts its clock) from monotonic `Uptime` (never moves backwards). It also owns timer scheduling (`SetTimeout`/`ClearTimeout`, `SetInterval`/`ClearInterval`) and reports `SupportsTimers()`.
 * - `SystemClock` reads `Date.now()` for wall time, `performance.now()` (or a wall anchor fallback) for uptime and schedules on the host's ambient timers. `CreateSystemClock()` builds an isolated instance with its own handle table.
 * - `CreateManualClock(StartMillis?, StartUptime?)` returns a deterministic `ManualClock`: `Advance(Milliseconds)` moves wall time and uptime together and fires due timers in due-time/insertion order (intervals reschedule), while `SetWallMillis(Millis)` moves wall time only so tests can prove wall jumps do not affect monotonic deadlines. Nothing reads the host clock or schedules host timers.
 * - `ScheduleTimeout(Clock, Callback, DelayMs)` and `ScheduleInterval(Clock, Callback, IntervalMs)` return a `Timer` whose `Cancel()` clears the underlying clock timer exactly once, whose `IsActive()` reports whether it can still fire, and whose `Unreference()` marks the host handle unreferenced where the host supports it (Node; a no-op elsewhere). `Sleep(Clock, DelayMs, Signal?)` resolves `"Elapsed"`, `"Cancelled"` (abort before or during the wait) or `"Unavailable"` (clock cannot schedule timers).
 * - `WithTimeout(Clock, Operation, TimeoutMs, Signal?)` races a promise against the injected clock and resolves `{ Kind: "Completed", Value }`, `{ Kind: "TimedOut" }` or `{ Kind: "Cancelled" }`; a rejected operation rejects the returned promise after clearing the timer.
 * - `Retry(Clock, Operation, Options)` runs up to `Attempts` calls, waits `DelayMs` between failures through `Sleep(Clock, ...)` and resolves `{ Kind: "Completed", Value, Attempts }`, `{ Kind: "Failed", Error, Attempts }` or `{ Kind: "Cancelled", Attempts }`.
 * - `CreateDebounce(Clock, Callback, DelayMs)` returns a trailing-edge debounce: every `Trigger(...Arguments)` replaces the pending arguments and restarts the single timer; `Flush()` invokes the callback immediately with the latest arguments if pending; `Cancel()` drops pending work without invoking; `Dispose()` cancels and refuses later triggers.
 * - `FormatUTCMillis`, `FormatLocalMillis(Millis, OffsetMinutes)`, `FormatOffset`, `LocalOffsetMinutes` and `FormatSystemLocalMillis` render canonical RFC 3339 timestamps for UTC, an explicit fixed UTC offset or the host's current offset.
 * - Mechanism classification: `Clock`, `ManualClock`, `Timer`, `SleepOutcome`, `TimeoutOutcome`, `RetryOptions`, `RetryOutcome` and `Debounce` are shared operational mechanisms around Containers (Hosted-owned runtime state); outcomes are tagged value atoms, not Entity rows.
 *
 * ## Limits
 *
 * - Wall-clock readings may move backwards on host clock adjustments; elapsed-time policies use `Uptime` only.
 * - `ManualClock` timers fire synchronously inside `Advance`; promises resolved by `Sleep`/`WithTimeout` settle in the following microtask.
 * - No ambient polling and no second scheduler: readiness, diagnostics, timeouts and retries receive a `Clock` by dependency injection and default to `SystemClock`.
 * - `FormatLocalMillis` takes an explicit fixed offset and does not model daylight-saving transitions; `LocalOffsetMinutes` reads the host offset for that instant. Timestamps are non-negative epoch milliseconds; non-finite inputs clamp to `0`.
 */

/** Opaque numeric handle returned by a `Clock`; `0` means no timer was scheduled. */
export type ClockTimerHandle = number;

/** Injectable clock: wall time, monotonic uptime and timer scheduling. */
export interface Clock {
	/** Wall-clock milliseconds since the Unix epoch (may jump with host adjustments). */
	WallMillis(): number;

	/** Monotonic milliseconds since this clock's origin; never moves backwards. */
	Uptime(): number;

	/** Whether this clock can schedule timers at all. */
	SupportsTimers(): boolean;

	/** Schedule `Callback` once after `DelayMs`; returns `0` when timers are unavailable. */
	SetTimeout(Callback: () => void, DelayMs: number): ClockTimerHandle;

	/** Clear a handle returned by `SetTimeout`. */
	ClearTimeout(Handle: ClockTimerHandle): void;

	/** Schedule `Callback` every `IntervalMs`; returns `0` when timers are unavailable. */
	SetInterval(Callback: () => void, IntervalMs: number): ClockTimerHandle;

	/** Clear a handle returned by `SetInterval`. */
	ClearInterval(Handle: ClockTimerHandle): void;

	/** Mark a timeout or interval handle unreferenced where the host supports it (Node); a no-op elsewhere. */
	Unreference?(Handle: ClockTimerHandle): void;
}

/** Deterministic test clock with explicit advancement and scheduled timers. */
export interface ManualClock extends Clock {
	/** Advance wall time and monotonic uptime by `Milliseconds`, firing due timers in order. */
	Advance(Milliseconds: number): void;

	/** Move wall time only to `Millis`; monotonic uptime is unchanged. */
	SetWallMillis(Millis: number): void;

	/** Number of timers currently scheduled (pending timeouts plus live intervals). */
	PendingTimers(): number;
}

/** Handle for one cancellable scheduled timer. */
export interface Timer {
	/** Cancel the timer; returns `true` only on the first successful cancellation of an active timer. */
	Cancel(): boolean;

	/** Whether the timer can still fire. */
	IsActive(): boolean;

	/** Mark the underlying host handle unreferenced where supported (Node); a no-op elsewhere. */
	Unreference(): void;
}

/** Why a cancellable sleep finished. */
export type SleepOutcome = "Elapsed" | "Cancelled" | "Unavailable";

/** Outcome of racing a promise against an injected clock timeout. */
export type TimeoutOutcome<Value> =
	| { readonly Kind: "Completed"; readonly Value: Value }
	| { readonly Kind: "TimedOut" }
	| { readonly Kind: "Cancelled" };

/** Options for `Retry`. */
export interface RetryOptions {
	/** Total attempts, clamped to at least one. */
	Attempts: number;

	/** Delay before the next attempt; a function receives the failed attempt number (1-based). */
	DelayMs: number | ((FailedAttempt: number) => number);

	/** Optional cancellation signal; aborts during an attempt or a delay yield `Cancelled`. */
	Signal?: AbortSignal | undefined;
}

/** Outcome of `Retry`. */
export type RetryOutcome<Value> =
	| {
			readonly Kind: "Completed";

			readonly Value: Value;

			readonly Attempts: number;
	  }
	| {
			readonly Kind: "Failed";

			readonly Error: unknown;

			readonly Attempts: number;
	  }
	| { readonly Kind: "Cancelled"; readonly Attempts: number };

/** Trailing-edge debounce bound to one injected clock. */
export interface Debounce<Arguments extends unknown[] = []> {
	/** Record the latest arguments and restart the delay timer. */
	Trigger(...Arguments: Arguments): void;

	/** Invoke the callback now with the latest pending arguments; returns whether work was pending. */
	Flush(): boolean;

	/** Drop pending work without invoking the callback; returns whether work was pending. */
	Cancel(): boolean;

	/** Cancel pending work and ignore every later `Trigger`. */
	Dispose(): void;

	/** Whether arguments are waiting to be delivered. */
	IsPending(): boolean;
}

/** Normalize a delay to a finite non-negative number. */
const NormalizeDelay = (Milliseconds: number): number =>
	Number.isFinite(Milliseconds) && Milliseconds > 0 ? Milliseconds : 0;

/** Create an isolated system clock with its own timer handle table. */
export const CreateSystemClock = (): Clock => {
	const Global = globalThis as any;

	const HasTimeout = typeof Global.setTimeout === "function";

	const HasInterval = typeof Global.setInterval === "function";

	const ReadPerformance = (): number | undefined => {
		try {
			const Performance = Global.performance;

			if (Performance && typeof Performance.now === "function") {
				return Performance.now() as number;
			}
		} catch {
			/* swallow-policy: justified expected host without performance.now; falls back to Date.now */
		}

		return undefined;
	};

	const Anchor = ReadPerformance() ?? Date.now();

	const Timeouts = new Map<number, unknown>();

	const Intervals = new Map<number, unknown>();

	let NextHandle = 1;

	return {
		WallMillis: () => Date.now(),

		Uptime: () => {
			const Monotonic = ReadPerformance();

			if (Monotonic !== undefined) return Monotonic;

			return Date.now() - Anchor;
		},

		SupportsTimers: () => HasTimeout,

		SetTimeout(Callback, DelayMs) {
			if (!HasTimeout) return 0;

			const Handle = NextHandle;

			NextHandle += 1;

			const Timer = Global.setTimeout(() => {
				Timeouts.delete(Handle);

				Callback();
			}, NormalizeDelay(DelayMs));

			Timeouts.set(Handle, Timer);

			return Handle;
		},

		ClearTimeout(Handle) {
			const Timer = Timeouts.get(Handle);

			if (Timer !== undefined) {
				Timeouts.delete(Handle);

				Global.clearTimeout(Timer);
			}
		},

		SetInterval(Callback, IntervalMs) {
			if (!HasInterval) return 0;

			const Handle = NextHandle;

			NextHandle += 1;

			Intervals.set(
				Handle,

				Global.setInterval(
					Callback,

					NormalizeDelay(IntervalMs),
				),
			);

			return Handle;
		},

		ClearInterval(Handle) {
			const Timer = Intervals.get(Handle);

			if (Timer !== undefined) {
				Intervals.delete(Handle);

				Global.clearInterval(Timer);
			}
		},

		Unreference(Handle) {
			const Timeout = Timeouts.get(Handle);

			if (Timeout !== undefined) {
				(Timeout as { unref?: () => void }).unref?.();

				return;
			}

			const Interval = Intervals.get(Handle);

			(Interval as { unref?: () => void } | undefined)?.unref?.();
		},
	};
};

/** Process-wide system clock used when a caller does not inject one. */
export const SystemClock: Clock = CreateSystemClock();

/** Create a deterministic manual clock starting at `StartMillis` wall time and `StartUptime` uptime. */
export const CreateManualClock = (
	StartMillis = 0,

	StartUptime = 0,
): ManualClock => {
	let Wall = Number.isFinite(StartMillis) ? StartMillis : 0;

	let Uptime = Number.isFinite(StartUptime) ? StartUptime : 0;

	let NextHandle = 1;

	let NextOrder = 0;

	type Entry = {
		Handle: number;

		Due: number;

		Interval: number | undefined;

		Order: number;

		Callback: () => void;
	};

	const Entries = new Map<number, Entry>();

	const Schedule = (
		Callback: () => void,

		DelayMs: number,

		IntervalMs: number | undefined,
	): number => {
		const Handle = NextHandle;

		NextHandle += 1;

		Entries.set(Handle, {
			Callback,
			Due: Uptime + NormalizeDelay(DelayMs),
			Handle,
			Interval: IntervalMs,
			Order: NextOrder,
		});

		NextOrder += 1;

		return Handle;
	};

	const Clear = (Handle: number): void => {
		Entries.delete(Handle);
	};

	const Advance = (Milliseconds: number): void => {
		if (!Number.isFinite(Milliseconds) || Milliseconds < 0) return;

		const Target = Uptime + Milliseconds;

		let Executions = 0;

		for (;;) {
			let Next: Entry | undefined;

			for (const Entry of Entries.values()) {
				if (Entry.Due > Target) continue;

				if (
					Next === undefined ||
					Entry.Due < Next.Due ||
					(Entry.Due === Next.Due && Entry.Order < Next.Order)
				) {
					Next = Entry;
				}
			}

			if (Next === undefined) break;

			Executions += 1;

			// Bound zero-delay intervals so a self-rescheduling callback cannot livelock Advance.
			if (Executions > 100000) break;

			const Step = Next.Due - Uptime;

			if (Step > 0) {
				Uptime = Next.Due;

				Wall += Step;
			}

			if (Next.Interval !== undefined) {
				Next.Due = Uptime + NormalizeDelay(Next.Interval);

				Next.Order = NextOrder;

				NextOrder += 1;
			} else {
				Entries.delete(Next.Handle);
			}

			Next.Callback();
		}

		const Remaining = Target - Uptime;

		if (Remaining > 0) {
			Uptime = Target;

			Wall += Remaining;
		}
	};

	return {
		Advance,

		ClearInterval: (Handle) => Clear(Handle),

		ClearTimeout: (Handle) => Clear(Handle),

		PendingTimers: () => Entries.size,

		SetInterval: (Callback, IntervalMs) =>
			Schedule(Callback, IntervalMs, IntervalMs),

		SetTimeout: (Callback, DelayMs) =>
			Schedule(Callback, DelayMs, undefined),

		SetWallMillis: (Millis) => {
			Wall = Number.isFinite(Millis) ? Millis : 0;
		},

		SupportsTimers: () => true,

		Uptime: () => Uptime,

		WallMillis: () => Wall,
	};
};

/** Schedule one cancellable timeout on `Clock`. */
export const ScheduleTimeout = (
	Clock: Clock,

	Callback: () => void,

	DelayMs: number,
): Timer => {
	let Active = true;

	let Fired = false;

	const Handle = Clock.SetTimeout(() => {
		if (!Active || Fired) return;

		Active = false;

		Fired = true;

		Callback();
	}, DelayMs);

	if (Handle === 0) Active = false;

	return {
		Cancel: () => {
			if (!Active) return false;

			Active = false;

			if (Handle !== 0) Clock.ClearTimeout(Handle);

			return true;
		},

		IsActive: () => Active,

		Unreference: () => {
			if (Handle !== 0) Clock.Unreference?.(Handle);
		},
	};
};

/** Schedule one cancellable interval on `Clock`. */
export const ScheduleInterval = (
	Clock: Clock,

	Callback: () => void,

	IntervalMs: number,
): Timer => {
	let Active = true;

	const Handle = Clock.SetInterval(() => {
		if (!Active) return;

		Callback();
	}, IntervalMs);

	if (Handle === 0) Active = false;

	return {
		Cancel: () => {
			if (!Active) return false;

			Active = false;

			if (Handle !== 0) Clock.ClearInterval(Handle);

			return true;
		},

		IsActive: () => Active,

		Unreference: () => {
			if (Handle !== 0) Clock.Unreference?.(Handle);
		},
	};
};

/** Sleep `DelayMs` on `Clock`, settling early as `"Cancelled"` when `Signal` aborts. */
export const Sleep = (
	Clock: Clock,

	DelayMs: number,

	Signal?: AbortSignal,
): Promise<SleepOutcome> => {
	if (Signal?.aborted) return Promise.resolve("Cancelled");

	if (!Number.isFinite(DelayMs) || DelayMs <= 0) {
		return Promise.resolve("Elapsed");
	}

	if (!Clock.SupportsTimers()) return Promise.resolve("Unavailable");

	return new Promise<SleepOutcome>((Resolve) => {
		let Settled = false;

		let Timer: Timer | undefined;

		/** Settle once, clearing the timer and abort listener. */
		const Finish = (Outcome: SleepOutcome): void => {
			if (Settled) return;

			Settled = true;

			Timer?.Cancel();

			try {
				Signal?.removeEventListener("abort", OnAbort);
			} catch {
				/* abort cleanup is best-effort */
			}

			Resolve(Outcome);
		};

		/** Cancellation settles the sleep without waiting for the deadline. */
		const OnAbort = (): void => Finish("Cancelled");

		try {
			if (Signal && !Signal.aborted) {
				Signal.addEventListener("abort", OnAbort, { once: true });
			}
		} catch {
			/* swallow-policy: justified expected signal without addEventListener support */
		}

		Timer = ScheduleTimeout(Clock, () => Finish("Elapsed"), DelayMs);

		if (!Timer.IsActive()) Finish("Unavailable");
	});
};

/** Race `Operation` against `TimeoutMs` measured by the injected `Clock`. */
export const WithTimeout = <Value>(
	Clock: Clock,

	Operation: Promise<Value>,

	TimeoutMs: number,

	Signal?: AbortSignal,
): Promise<TimeoutOutcome<Value>> => {
	if (Signal?.aborted) return Promise.resolve({ Kind: "Cancelled" });

	return new Promise<TimeoutOutcome<Value>>((Resolve, Reject) => {
		let Settled = false;

		let Timer: Timer | undefined;

		/** Settle once, clearing the timer and abort listener. */
		const Cleanup = (): void => {
			Timer?.Cancel();

			try {
				Signal?.removeEventListener("abort", OnAbort);
			} catch {
				/* abort cleanup is best-effort */
			}
		};

		/** Resolve the first winning outcome. */
		const Complete = (Outcome: TimeoutOutcome<Value>): void => {
			if (Settled) return;

			Settled = true;

			Cleanup();

			Resolve(Outcome);
		};

		/** Cancellation wins over timeout and completion once observed. */
		const OnAbort = (): void => Complete({ Kind: "Cancelled" });

		try {
			if (Signal && !Signal.aborted) {
				Signal.addEventListener("abort", OnAbort, { once: true });
			}
		} catch {
			/* swallow-policy: justified expected signal without addEventListener support */
		}

		if (Clock.SupportsTimers()) {
			Timer = ScheduleTimeout(
				Clock,

				() => Complete({ Kind: "TimedOut" }),

				TimeoutMs,
			);

			if (!Timer.IsActive()) Timer = undefined;
		}

		Operation.then(
			(Value) => Complete({ Kind: "Completed", Value }),

			(Error) => {
				if (Settled) return;

				Settled = true;

				Cleanup();

				Reject(Error);
			},
		);
	});
};

/** Run `Operation` up to `Options.Attempts` times, delaying retries through the injected clock. */
export const Retry = async <Value>(
	Clock: Clock,

	Operation: (Attempt: number) => Promise<Value>,

	Options: RetryOptions,
): Promise<RetryOutcome<Value>> => {
	const Attempts = Number.isFinite(Options.Attempts)
		? Math.max(1, Math.floor(Options.Attempts))
		: 1;

	for (let Attempt = 1; Attempt <= Attempts; Attempt += 1) {
		if (Options.Signal?.aborted) {
			return { Attempts: Attempt - 1, Kind: "Cancelled" };
		}

		try {
			const Value = await Operation(Attempt);

			return { Attempts: Attempt, Kind: "Completed", Value };
		} catch (Error) {
			if (Attempt >= Attempts) {
				return { Attempts: Attempt, Error, Kind: "Failed" };
			}

			if (
				(await Sleep(
					Clock,

					typeof Options.DelayMs === "function"
						? Options.DelayMs(Attempt)
						: Options.DelayMs,

					Options.Signal,
				)) !== "Elapsed"
			) {
				return { Attempts: Attempt, Kind: "Cancelled" };
			}
		}
	}

	return { Attempts: 0, Kind: "Cancelled" };
};

/** Create a trailing-edge debounce bound to `Clock`. */
export const CreateDebounce = <Arguments extends unknown[] = []>(
	Clock: Clock,

	Callback: (...Arguments: Arguments) => void,

	DelayMs: number,
): Debounce<Arguments> => {
	let Timer: Timer | undefined;

	let PendingArguments: Arguments | undefined;

	let Disposed = false;

	/** Drop pending work and clear the timer; returns whether work was pending. */
	const Cancel = (): boolean => {
		const Pending = PendingArguments !== undefined;

		Timer?.Cancel();

		Timer = undefined;

		PendingArguments = undefined;

		return Pending;
	};

	/** Deliver the latest pending arguments exactly once. */
	const Fire = (): void => {
		const Arguments = PendingArguments;

		PendingArguments = undefined;

		Timer = undefined;

		if (Arguments !== undefined) Callback(...Arguments);
	};

	return {
		Trigger(...Arguments) {
			if (Disposed) return;

			PendingArguments = Arguments;

			Timer?.Cancel();

			Timer = ScheduleTimeout(Clock, Fire, DelayMs);

			if (!Timer.IsActive()) Timer = undefined;
		},

		Flush() {
			if (PendingArguments === undefined) return false;

			Timer?.Cancel();

			Timer = undefined;

			Fire();

			return true;
		},

		Cancel,

		Dispose() {
			if (Disposed) return;

			Disposed = true;

			Cancel();
		},

		IsPending: () => PendingArguments !== undefined,
	};
};

/** Render a fixed UTC offset as `+HH:MM` or `-HH:MM` (clamped to `-1439..=1439`). */
export const FormatOffset = (OffsetMinutes: number): string => {
	const Raw = Number.isFinite(OffsetMinutes) ? Math.trunc(OffsetMinutes) : 0;

	const Offset = Math.max(-1439, Math.min(1439, Raw));

	const Sign = Offset < 0 ? "-" : "+";

	const Absolute = Math.abs(Offset);

	return `${Sign}${String(Math.floor(Absolute / 60)).padStart(2, "0")}:${String(Absolute % 60).padStart(2, "0")}`;
};

/** Clamp epoch milliseconds to a finite non-negative integer. */
const NormalizeMillis = (Millis: number): number =>
	Number.isFinite(Millis) ? Math.max(0, Math.trunc(Millis)) : 0;

/** Format epoch milliseconds as UTC RFC 3339 with millisecond precision. */
export const FormatUTCMillis = (Millis: number): string =>
	new Date(NormalizeMillis(Millis)).toISOString();

/** Format epoch milliseconds in a fixed offset from UTC in minutes. */
export const FormatLocalMillis = (
	Millis: number,

	OffsetMinutes: number,
): string => {
	const Raw = Number.isFinite(OffsetMinutes) ? Math.trunc(OffsetMinutes) : 0;

	const Offset = Math.max(-1439, Math.min(1439, Raw));

	return (
		new Date(NormalizeMillis(Millis) + Offset * 60_000)
			.toISOString()
			.slice(0, -1) + FormatOffset(Offset)
	);
};

/** Host UTC offset in minutes at `Millis` (positive east of UTC). */
export const LocalOffsetMinutes = (Millis: number = Date.now()): number => {
	const Offset = -new Date(NormalizeMillis(Millis)).getTimezoneOffset();

	return Offset === 0 ? 0 : Offset;
};

/** Format epoch milliseconds in the host's local timezone at that instant. */
export const FormatSystemLocalMillis = (Millis: number): string =>
	FormatLocalMillis(Millis, LocalOffsetMinutes(Millis));
