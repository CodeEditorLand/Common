/**
 * # Common/TypeScript/Function/CoordinateReadiness.ts: event-driven readiness gate, readiness wait and ordered event sequencer.
 *
 * @module CoordinateReadiness
 *
 * ## Contract
 *
 * - `CreateReadinessGate(<Options>) -> <Gate>`: evaluates `IsReady(Read())` at call time and on every configured event. `WhenReady(Apply, Key?)` runs `Apply` immediately when ready and idle, otherwise queues it. Queued applies run in FIFO order; a repeated `Key` replaces the earlier pending apply in place (latest payload wins). A rejected apply never drops the rest; `false` retains the apply for the next event and `void`/`true` drops it. No timer is created unless `FallbackIntervalMs > 0` and `MaxFallbackChecks > 0`. Listeners are attached only while work is pending and are detached when the queue drains or the gate is disposed.
 * - `WaitForReadiness(<Options>) -> Promise<Value | undefined>`: checks `Resolve(Read())` immediately and again on every configured event, resolves with the first defined value, or resolves `undefined` on `TimeoutMs` expiry or when `Signal` aborts. Always removes listeners, timer and abort handler before settling. Duplicate or late events after settlement are ignored.
 * - `CreateEventSequencer(<Options>) -> <Sequencer>`: consumes frames from events (or `Accept(Sequence, Frame)`) and delivers them strictly in ascending sequence order starting at `StartSequence` (default 0). Frames below the expected sequence and repeated buffered frames are counted as duplicates and dropped; frames above the expected sequence are buffered up to `MaxBuffered` (default 256) with `Overflow` (`DropOldest` default, or `DropNewest`). `Cancel()` clears buffered frames, detaches listeners and makes later frames no-ops.
 * - Reordered readiness events are safe by construction: every event re-evaluates the live predicate, so an event that arrives before the state is ready never drains the queue and a later event that observes readiness does.
 *
 * ## Limits
 *
 * - No ambient polling: `FallbackIntervalMs`/`MaxFallbackChecks` exist only for legacy callers that explicitly opt in to a bounded fallback check.
 * - Timers come from the injected `Clock` (`Options.Clock`, default `SystemClock`) through `ScheduleInterval`/`ScheduleTimeout`; a test injects `CreateManualClock` to drive fallback checks and timeouts deterministically. A clock without timer support only gets immediate checks and event-driven wakeups.
 * - Cancellation is final: `Dispose`, `Cancel`, timeout expiry and `AbortSignal` clear every clock timer and listener they own.
 * - The gate never interprets the context; callers supply `Read`, `IsReady` and each apply closure reads its own handles at dispatch time.
 * - The sequencer orders only frames that carry an explicit numeric sequence; transports without sequence numbers keep their arrival order.
 */

import type {
	Container,
	ContainerCount,
	Kind,
	NoFacets,
} from "../Interface/Container.js";
import {
	ScheduleInterval,
	ScheduleTimeout,
	SystemClock,
	type Clock,
} from "./Clock.js";
import { CreateContainer, ToContainerCount } from "./Container.js";

/** Minimal event target shared by the readiness gate and wait (`window`, `globalThis`, or a test fake). */
export type ReadinessEventTarget = {
	addEventListener: (
		Type: string,

		Handler: () => void,

		Options?: { once?: boolean },
	) => void;

	removeEventListener: (Type: string, Handler: () => void) => void;
};

/** Event target whose handler receives the dispatched event (used by the sequencer). */
export type SequencedEventTarget = {
	addEventListener: (
		Type: string,

		Handler: (Event?: any) => void,

		Options?: { once?: boolean },
	) => void;

	removeEventListener: (Type: string, Handler: (Event?: any) => void) => void;
};

/** Overflow policy once a bounded queue or buffer reaches capacity. */
export type ReadinessOverflow = "DropOldest" | "DropNewest";

/** Result of one readiness apply: `false` keeps the call queued for the next event. */
export type ReadinessApply = () => boolean | void;

/** Typed body of the counter snapshot for one readiness gate (monotonic except `Pending`). */
export interface ReadinessGateStatsBody {
	/** Calls currently waiting in the queue. */
	readonly Pending: ContainerCount;

	/** Calls admitted to the pending queue. */
	readonly Enqueued: ContainerCount;

	/** Keyed calls that replaced a queued/older call for the same key. */
	readonly Coalesced: ContainerCount;

	/** Apply runs that returned `void`/`true`. */
	readonly Applied: ContainerCount;

	/** Apply runs that returned `false` and were retained for the next event. */
	readonly Retained: ContainerCount;

	/** Apply runs that threw (dropped after the failure is isolated). */
	readonly Failed: ContainerCount;

	/** Pending calls dropped through `Cancel`, a keyed supersede or `Dispose`. */
	readonly Cancelled: ContainerCount;

	/** Pending calls evicted/refused by the bounded queue. */
	readonly Dropped: ContainerCount;

	/** Configured events observed while the gate had pending work. */
	readonly Events: ContainerCount;

	/** Optional legacy fallback timer ticks run by this gate. */
	readonly PollAttempts: ContainerCount;
}

/** Kind schema of one readiness gate counter snapshot Container row. */
export interface ReadinessGateStatsKind extends Kind {
	readonly Body: ReadinessGateStatsBody;

	readonly Name: "ReadinessGateStats";

	readonly Facets: NoFacets;
}

/** Typed counter snapshot for one readiness gate as a Container row. */
export type ReadinessGateStats = Container<ReadinessGateStatsKind>;

/** Options for `CreateReadinessGate`. */
export interface ReadinessGateOptions<Context = unknown> {
	/** Read the live context at readiness-check time. */
	Read: () => Context | null | undefined;

	/** Readiness predicate; defaults to `Context` being non-nullish. */
	IsReady?: (Context: Context | null | undefined) => boolean;

	/** Events that may make the gate ready; every event re-evaluates `IsReady`. */
	Events: readonly string[];

	/** Explicit event target (tests / non-DOM hosts); defaults to `window` then `globalThis`. */
	Target?: ReadinessEventTarget | null | undefined;

	/** Maximum pending calls before overflow; default 4096. `0` or `Infinity` disables the bound. */
	MaxPending?: number | undefined;

	/** Which call to drop at capacity; default `"DropOldest"`. */
	Overflow?: ReadinessOverflow | undefined;

	/** Optional legacy fallback check interval in ms; default 0 (event-only, no timer). */
	FallbackIntervalMs?: number | undefined;

	/** Maximum fallback checks; default 0 (event-only, no timer). */
	MaxFallbackChecks?: number | undefined;

	/** Clock that schedules the legacy fallback interval; default `SystemClock`. */
	Clock?: Clock | undefined;
}

/** Handle returned by `CreateReadinessGate`. */
export interface ReadinessGate<Context = unknown> {
	/** True when the gate's readiness predicate currently passes. */
	IsReady(): boolean;

	/** Read the live context (may be null/undefined). */
	Read(): Context | null | undefined;

	/** Run `Apply` now when ready and idle, else queue it (latest wins for a repeated `Key`). */
	WhenReady(Apply: ReadinessApply, Key?: string): void;

	/** Drain the queue now when ready. */
	Flush(): void;

	/** Drop the pending call for `Key`. */
	Cancel(Key: string): void;

	/** Drop queued work, timers and event listeners. */
	Dispose(): void;

	/** Number of queued calls. */
	PendingCount(): number;

	/** Typed snapshot of the gate's queue and outcome counters. */
	Stats(): ReadinessGateStats;
}

/** Resolve the event target: explicit target wins, else `window`, else `globalThis`. */
export const ResolveReadinessTarget = (
	Explicit?: ReadinessEventTarget | null,
): ReadinessEventTarget | undefined => {
	if (Explicit) return Explicit;

	try {
		const Global = globalThis as any;

		const Window = Global.window;

		if (
			Window &&
			typeof Window.addEventListener === "function" &&
			typeof Window.removeEventListener === "function"
		) {
			return Window;
		}

		if (
			typeof Global.addEventListener === "function" &&
			typeof Global.removeEventListener === "function"
		) {
			return Global;
		}
	} catch {
		/* no DOM events available */
	}

	return undefined;
};

/** Create one bounded, event-driven readiness gate over `Read`. */
export const CreateReadinessGate = <Context = unknown>(
	Options: ReadinessGateOptions<Context>,
): ReadinessGate<Context> => {
	const Events = Options.Events;

	const Clock = Options.Clock ?? SystemClock;

	const MaxPending = Options.MaxPending ?? 4096;

	const Overflow: ReadinessOverflow = Options.Overflow ?? "DropOldest";

	const Bounded = Number.isFinite(MaxPending) && MaxPending > 0;

	const FallbackIntervalMs = Options.FallbackIntervalMs ?? 0;

	const MaxFallbackChecks = Options.MaxFallbackChecks ?? 0;

	type Entry = { Key?: string | undefined; Apply: ReadinessApply };

	const Pending: Entry[] = [];

	let Timer: ReturnType<typeof ScheduleInterval> | undefined;

	let FallbackChecks = 0;

	let RemoveListeners: (() => void) | undefined;

	let Disposed = false;

	const Counters = {
		Applied: 0,

		Cancelled: 0,

		Coalesced: 0,

		Dropped: 0,

		Enqueued: 0,

		Events: 0,

		Failed: 0,

		PollAttempts: 0,

		Retained: 0,
	};

	/** Read the live context without throwing. */
	const Read = (): Context | null | undefined => {
		try {
			return Options.Read();
		} catch {
			return undefined;
		}
	};

	/** Evaluate the readiness predicate against the live context. */
	const IsReady = (): boolean => {
		const Current = Read();

		try {
			if (Options.IsReady) return !!Options.IsReady(Current);

			return Current !== null && Current !== undefined;
		} catch {
			return false;
		}
	};

	/** Stop the optional fallback timer and reset its check budget. */
	const StopTimer = (): void => {
		if (Timer !== undefined) {
			Timer.Cancel();

			Timer = undefined;
		}

		FallbackChecks = 0;
	};

	/** Subscribe to the configured events once, lazily while work is pending. */
	const ArmListeners = (): void => {
		if (Disposed || RemoveListeners) return;

		const Target = ResolveReadinessTarget(Options.Target);

		if (!Target) return;

		const Attached: string[] = [];

		/** Every event re-evaluates the live predicate; duplicates are idempotent. */
		const OnEvent = (): void => {
			Counters.Events += 1;

			Flush();
		};

		for (const Event of Events) {
			try {
				Target.addEventListener(Event, OnEvent);

				Attached.push(Event);
			} catch {
				/* skip this event */
			}
		}

		if (Attached.length > 0) {
			RemoveListeners = () => {
				for (const Event of Attached) {
					try {
						Target.removeEventListener(Event, OnEvent);
					} catch {
						/* listener cleanup is best-effort */
					}
				}
			};
		}
	};

	/** Remove the event listeners. */
	const DisarmListeners = (): void => {
		const Remove = RemoveListeners;

		RemoveListeners = undefined;

		try {
			Remove?.();
		} catch {
			/* listener cleanup is best-effort */
		}
	};

	/** Start the optional bounded fallback timer while work is pending. */
	const EnsureTimer = (): void => {
		if (
			Disposed ||
			Timer !== undefined ||
			FallbackIntervalMs <= 0 ||
			MaxFallbackChecks <= 0
		) {
			return;
		}

		FallbackChecks = 0;

		Timer = ScheduleInterval(
			Clock,

			() => {
				FallbackChecks += 1;

				Counters.PollAttempts += 1;

				Flush();

				if (
					Pending.length === 0 ||
					FallbackChecks > MaxFallbackChecks
				) {
					StopTimer();
				}
			},

			FallbackIntervalMs,
		);

		if (!Timer.IsActive()) Timer = undefined;
	};

	/** Insert or replace a pending call; keyed entries keep their original position. */
	const Enqueue = (Apply: ReadinessApply, Key?: string): void => {
		if (Key !== undefined) {
			const Existing = Pending.find((Entry) => Entry.Key === Key);

			if (Existing) {
				Existing.Apply = Apply;

				Counters.Coalesced += 1;

				return;
			}
		}

		if (Bounded && Pending.length >= MaxPending) {
			if (Overflow === "DropNewest") {
				Counters.Dropped += 1;

				return;
			}

			Pending.shift();

			Counters.Dropped += 1;
		}

		Pending.push({ Apply, Key });

		Counters.Enqueued += 1;
	};

	/** Release the timer and listeners when no work remains. */
	const Release = (): void => {
		if (Pending.length === 0) {
			StopTimer();

			DisarmListeners();
		}
	};

	/** Drain the queue in order when the gate is ready. */
	const Flush = (): void => {
		if (Disposed) return;

		if (Pending.length === 0) {
			StopTimer();

			DisarmListeners();

			return;
		}

		if (!IsReady()) return;

		const Batch = Pending.splice(0, Pending.length);

		const Retained: Entry[] = [];

		for (const Entry of Batch) {
			try {
				if (Entry.Apply() === false) {
					Counters.Retained += 1;

					Retained.push(Entry);
				} else {
					Counters.Applied += 1;
				}
			} catch {
				Counters.Failed += 1;

				/* one rejected payload must not drop the rest */
			}
		}

		if (Retained.length > 0) Pending.unshift(...Retained);

		Release();
	};

	/** Run now when ready and idle, otherwise queue for the next event. */
	const WhenReady = (Apply: ReadinessApply, Key?: string): void => {
		if (Disposed) return;

		const Ready = IsReady();

		if (Ready && Key !== undefined) {
			// Keyed gates (statusbar latest-per-id, per-channel service calls)
			// always attempt the current call now; a success supersedes any
			// older queued call for the same key.
			if (Apply() !== false) {
				for (let Index = Pending.length - 1; Index >= 0; Index -= 1) {
					if (Pending[Index]!.Key === Key) {
						Pending.splice(Index, 1);

						Counters.Coalesced += 1;
					}
				}

				Counters.Applied += 1;

				Release();

				return;
			}
		} else if (Ready && Pending.length === 0) {
			if (Apply() !== false) {
				Counters.Applied += 1;

				return;
			}

			Counters.Retained += 1;
		}

		Enqueue(Apply, Key);

		ArmListeners();

		EnsureTimer();
	};

	/** Drop the pending call for one key. */
	const Cancel = (Key: string): void => {
		for (let Index = Pending.length - 1; Index >= 0; Index -= 1) {
			if (Pending[Index]!.Key === Key) {
				Pending.splice(Index, 1);

				Counters.Cancelled += 1;
			}
		}

		Release();
	};

	/** Drop every pending call, timer and listener. */
	const Dispose = (): void => {
		if (Disposed) return;

		Disposed = true;

		Counters.Cancelled += Pending.length;

		Pending.length = 0;

		StopTimer();

		DisarmListeners();
	};

	return {
		Cancel,

		Dispose,

		Flush,

		IsReady,

		PendingCount: () => Pending.length,

		Read,

		Stats: () =>
			CreateContainer<ReadinessGateStatsKind>("ReadinessGateStats", {
				Applied: ToContainerCount(Counters.Applied),

				Cancelled: ToContainerCount(Counters.Cancelled),

				Coalesced: ToContainerCount(Counters.Coalesced),

				Dropped: ToContainerCount(Counters.Dropped),

				Enqueued: ToContainerCount(Counters.Enqueued),

				Events: ToContainerCount(Counters.Events),

				Failed: ToContainerCount(Counters.Failed),

				Pending: ToContainerCount(Pending.length),

				PollAttempts: ToContainerCount(Counters.PollAttempts),

				Retained: ToContainerCount(Counters.Retained),
			}),

		WhenReady,
	};
};

/** Options for `WaitForReadiness`. */
export interface ReadinessWaitOptions<Context = unknown, Value = Context> {
	/** Read the live context. */
	Read: () => Context | null | undefined;

	/** Return the resolved value when ready, or `undefined` while not ready. */
	Resolve: (Context: Context | null | undefined) => Value | undefined;

	/** Events that may make the wait resolve; every event re-checks `Resolve`. */
	Events: readonly string[];

	/** Total wait budget in ms; default 30000. */
	TimeoutMs?: number | undefined;

	/** Explicit event target; defaults to `window` then `globalThis`. */
	Target?: ReadinessEventTarget | null | undefined;

	/** Optional cancellation signal; aborting settles the wait with `undefined`. */
	Signal?: AbortSignal | undefined;

	/** Optional legacy fallback check interval in ms; default 0 (event-only, no timer). */
	FallbackIntervalMs?: number | undefined;

	/** Clock that schedules the timeout and legacy fallback interval; default `SystemClock`. */
	Clock?: Clock | undefined;
}

/**
 * Resolve once `Resolve(Read())` returns a defined value, on the configured
 * events, or settle `undefined` when the timeout expires or `Signal` aborts.
 */
export const WaitForReadiness = async <Context = unknown, Value = Context>(
	Options: ReadinessWaitOptions<Context, Value>,
): Promise<Value | undefined> => {
	/** Check readiness without throwing. */
	const Check = (): Value | undefined => {
		try {
			return Options.Resolve(Options.Read());
		} catch {
			return undefined;
		}
	};

	const Immediate = Check();

	if (Immediate !== undefined) return Immediate;

	if (Options.Signal?.aborted) return undefined;

	const Clock = Options.Clock ?? SystemClock;

	if (!Clock.SupportsTimers()) return undefined;

	const TimeoutMs = Options.TimeoutMs ?? 30000;

	const FallbackIntervalMs = Options.FallbackIntervalMs ?? 0;

	const Target = ResolveReadinessTarget(Options.Target);

	const Signal = Options.Signal;

	return await new Promise<Value | undefined>((Finish) => {
		let Done = false;

		let Timer: ReturnType<typeof ScheduleTimeout> | undefined;

		let Fallback: ReturnType<typeof ScheduleInterval> | undefined;

		const Detach: Array<() => void> = [];

		/** Settle once and release the timer, listeners and abort handler. */
		const Complete = (Value: Value | undefined): void => {
			if (Done) return;

			Done = true;

			Timer?.Cancel();

			Fallback?.Cancel();

			for (const Remove of Detach) {
				try {
					Remove();
				} catch {
					/* listener cleanup is best-effort */
				}
			}

			try {
				Signal?.removeEventListener("abort", OnAbort);
			} catch {
				/* abort cleanup is best-effort */
			}

			Finish(Value);
		};

		/** Resolve on the first defined value; duplicate events are no-ops after `Done`. */
		const OnCheck = (): void => {
			if (Done) return;

			const Ready = Check();

			if (Ready !== undefined) Complete(Ready);
		};

		/** Cancellation settles the wait without a value. */
		const OnAbort = (): void => {
			Complete(undefined);
		};

		if (Target) {
			for (const Event of Options.Events) {
				try {
					Target.addEventListener(Event, OnCheck);

					Detach.push(() =>
						Target.removeEventListener(Event, OnCheck),
					);
				} catch {
					/* skip this event */
				}
			}
		}

		try {
			if (Signal && !Signal.aborted) {
				Signal.addEventListener("abort", OnAbort, { once: true });
			}
		} catch {
			/* signal may not support listeners */
		}

		Timer = ScheduleTimeout(Clock, () => Complete(Check()), TimeoutMs);

		if (FallbackIntervalMs > 0) {
			Fallback = ScheduleInterval(Clock, OnCheck, FallbackIntervalMs);
		}
	});
};

/** Typed body of the counter snapshot for one event sequencer. */
export interface EventSequencerStatsBody {
	/** Frames delivered in ascending sequence order. */
	readonly Delivered: ContainerCount;

	/** Late or already-buffered frames ignored as duplicates. */
	readonly Duplicate: ContainerCount;

	/** Out-of-order frames currently held for a missing predecessor. */
	readonly Buffered: ContainerCount;

	/** Buffered frames evicted or refused by the bound. */
	readonly Dropped: ContainerCount;

	/** Deliveries that threw (the sequence still advances so later frames are not stalled). */
	readonly Failed: ContainerCount;

	/** Buffered frames discarded by `Cancel`/`Dispose`. */
	readonly Cancelled: ContainerCount;
}

/** Kind schema of one event sequencer counter snapshot Container row. */
export interface EventSequencerStatsKind extends Kind {
	readonly Body: EventSequencerStatsBody;

	readonly Name: "EventSequencerStats";

	readonly Facets: NoFacets;
}

/** Typed counter snapshot for one event sequencer as a Container row. */
export type EventSequencerStats = Container<EventSequencerStatsKind>;

/** Options for `CreateEventSequencer`. */
export interface EventSequencerOptions<Frame = unknown> {
	/** Events that carry frames; every event is read through `ReadSequence`. */
	Events: readonly string[];

	/** Explicit event target; defaults to `window` then `globalThis`. */
	Target?: SequencedEventTarget | null | undefined;

	/** Extract the frame's sequence number; return `undefined` to ignore the event. */
	ReadSequence: (Event: unknown) => number | undefined;

	/** Extract the frame from the event; defaults to the event itself. */
	ReadFrame?: (Event: unknown) => Frame;

	/** Deliver frames strictly in ascending sequence order starting at `StartSequence`. */
	Deliver: (Frame: Frame, Sequence: number) => void;

	/** First expected sequence number; default 0. */
	StartSequence?: number | undefined;

	/** Maximum buffered out-of-order frames; default 256. `0` or `Infinity` disables the bound. */
	MaxBuffered?: number | undefined;

	/** Which buffered frame to drop at capacity; default `"DropOldest"`. */
	Overflow?: ReadinessOverflow | undefined;
}

/** Handle returned by `CreateEventSequencer`. */
export interface EventSequencer<Frame = unknown> {
	/** Feed one frame directly (non-event transports and tests). */
	Accept(Sequence: number, Frame: Frame): void;

	/** Clear buffered frames, detach listeners and ignore every later frame. */
	Cancel(): void;

	/** Alias of `Cancel` for lifecycle symmetry with the readiness gate. */
	Dispose(): void;

	/** Number of buffered out-of-order frames. */
	BufferedCount(): number;

	/** Next sequence number that will be delivered. */
	ExpectedSequence(): number;

	/** Typed snapshot of the sequencer's counters. */
	Stats(): EventSequencerStats;
}

/**
 * Create one ordered event/frame sequencer: duplicates are dropped, delayed
 * frames wait for their missing predecessors, and cancellation is final.
 */
export const CreateEventSequencer = <Frame = unknown>(
	Options: EventSequencerOptions<Frame>,
): EventSequencer<Frame> => {
	const StartSequence = Options.StartSequence ?? 0;

	const MaxBuffered = Options.MaxBuffered ?? 256;

	const Overflow: ReadinessOverflow = Options.Overflow ?? "DropOldest";

	const Bounded = Number.isFinite(MaxBuffered) && MaxBuffered > 0;

	const Buffered = new Map<number, Frame>();

	/** Evicted sequence numbers that the drain loop skips so a dropped frame cannot stall later frames forever. */
	const Skipped = new Set<number>();

	let NextSequence = StartSequence;

	let Cancelled = false;

	let RemoveListeners: (() => void) | undefined;

	const Counters = {
		Cancelled: 0,

		Delivered: 0,

		Dropped: 0,

		Duplicate: 0,

		Failed: 0,
	};

	/** Deliver buffered frames that are now contiguous; a throwing receiver does not stall the sequence. */
	const Drain = (): void => {
		while (!Cancelled) {
			if (Skipped.has(NextSequence)) {
				Skipped.delete(NextSequence);

				NextSequence += 1;

				continue;
			}

			if (!Buffered.has(NextSequence)) break;

			const Current = NextSequence;

			const CurrentFrame = Buffered.get(Current) as Frame;

			Buffered.delete(Current);

			NextSequence += 1;

			try {
				Options.Deliver(CurrentFrame, Current);

				Counters.Delivered += 1;
			} catch {
				Counters.Failed += 1;
			}
		}
	};

	/** Accept one frame: drop duplicates, deliver in-order, buffer gaps. */
	const Accept = (Sequence: number, Frame: Frame): void => {
		if (Cancelled || !Number.isFinite(Sequence)) return;

		if (Sequence < NextSequence) {
			Counters.Duplicate += 1;

			return;
		}

		// A frame that was evicted at capacity and now arrives late is a duplicate of the abandoned slot.
		if (Skipped.has(Sequence)) {
			Counters.Duplicate += 1;

			return;
		}

		if (Sequence === NextSequence) {
			NextSequence += 1;

			try {
				Options.Deliver(Frame, Sequence);

				Counters.Delivered += 1;
			} catch {
				Counters.Failed += 1;
			}

			Drain();

			return;
		}

		if (Buffered.has(Sequence)) {
			Counters.Duplicate += 1;

			return;
		}

		if (Bounded && Buffered.size >= MaxBuffered) {
			if (Overflow === "DropNewest") {
				Counters.Dropped += 1;

				return;
			}

			let Oldest: number | undefined;

			for (const Key of Buffered.keys()) {
				if (Oldest === undefined || Key < Oldest) Oldest = Key;
			}

			if (Oldest !== undefined) {
				Buffered.delete(Oldest);

				Skipped.add(Oldest);

				Counters.Dropped += 1;
			}
		}

		Buffered.set(Sequence, Frame);

		Drain();
	};

	/** Read one event and feed its frame into the sequencer. */
	const OnEvent = (Event?: any): void => {
		let Sequence: number | undefined;

		try {
			Sequence = Options.ReadSequence(Event);
		} catch {
			return;
		}

		if (Sequence === undefined) return;

		let Frame: Frame;

		try {
			Frame = Options.ReadFrame
				? Options.ReadFrame(Event)
				: (Event as Frame);
		} catch {
			return;
		}

		Accept(Sequence, Frame);
	};

	const Target = ResolveReadinessTarget(
		Options.Target as ReadinessEventTarget | null | undefined,
	) as SequencedEventTarget | undefined;

	if (Target) {
		const Attached: string[] = [];

		for (const Event of Options.Events) {
			try {
				Target.addEventListener(Event, OnEvent);

				Attached.push(Event);
			} catch {
				/* skip this event */
			}
		}

		if (Attached.length > 0) {
			RemoveListeners = () => {
				for (const Event of Attached) {
					try {
						Target.removeEventListener(Event, OnEvent);
					} catch {
						/* listener cleanup is best-effort */
					}
				}
			};
		}
	}

	/** Clear buffered frames, detach listeners and ignore later frames. */
	const Cancel = (): void => {
		if (Cancelled) return;

		Cancelled = true;

		Counters.Cancelled += Buffered.size;

		Buffered.clear();

		Skipped.clear();

		const Remove = RemoveListeners;

		RemoveListeners = undefined;

		try {
			Remove?.();
		} catch {
			/* listener cleanup is best-effort */
		}
	};

	return {
		Accept,

		BufferedCount: () => Buffered.size,

		Cancel,

		Dispose: Cancel,

		ExpectedSequence: () => NextSequence,

		Stats: () =>
			CreateContainer<EventSequencerStatsKind>("EventSequencerStats", {
				Buffered: ToContainerCount(Buffered.size),

				Cancelled: ToContainerCount(Counters.Cancelled),

				Delivered: ToContainerCount(Counters.Delivered),

				Dropped: ToContainerCount(Counters.Dropped),

				Duplicate: ToContainerCount(Counters.Duplicate),

				Failed: ToContainerCount(Counters.Failed),
			}),
	};
};
