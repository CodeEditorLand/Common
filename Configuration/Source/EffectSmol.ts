/**
 * EffectSmol - lightweight Effect-TS replacement for Land.
 *
 * Replaces the `"effect"` npm package with plain TypeScript async/await.
 * No external dependencies. Designed to drop-in replace every Effect-TS
 * call site in Wind, Cocoon, and Sky.
 */

// ──────────────────────────────────────────────
// Async value types (replace Effect<T, E>)
// ──────────────────────────────────────────────

export type AsyncOk<T> = { readonly ok: true; readonly value: T };

export type AsyncErr<E extends string = string> = {

	readonly ok: false;

	readonly error: { readonly type: E; readonly cause?: unknown };
};

export type Async<T, E extends string = string> = Promise<
	AsyncOk<T> | AsyncErr<E>
>;

// ──────────────────────────────────────────────
// Async namespace - mirrors Effect API surface
// ──────────────────────────────────────────────

const succeed = <T>(value: T): AsyncOk<T> => ({ ok: true, value }) as const;

const fail = <E extends string>(type: E, cause?: unknown): AsyncErr<E> =>
	({ ok: false, error: { type, cause } }) as const;

const voidOk: AsyncOk<void> = { ok: true, value: undefined };

const from = async <T>(fn: () => Promise<T>): Async<T> => {

	try {
		return succeed(await fn());
	} catch (cause) {
		return fail("UnhandledError", cause);
	}
};

const tryFn = async <T>(fn: () => T): Async<T> => {

	try {
		return succeed(fn());
	} catch (cause) {
		return fail("UnhandledError", cause);
	}
};

const map = async <T, U, E extends string>(
	a: Async<T, E>,

	fn: (value: T) => U,
): Async<U, E> => {

	const r = await a;

	if (r.ok) return succeed(fn(r.value)) as AsyncOk<U>;

	return r as unknown as AsyncErr<E>;
};

const flatMap = async <T, U, E extends string, F extends string>(
	a: Async<T, E>,

	fn: (value: T) => Async<U, F>,
): Async<U, E | F> => {

	const r = await a;

	if (r.ok) return fn(r.value) as Async<U, E | F>;

	return r as unknown as AsyncErr<E>;
};

const catchError = async <T, E extends string>(
	a: Async<T, E>,

	fn: (error: { type: E; cause?: unknown }) => Async<T>,
): Async<T> => {

	const r = await a;

	if (!r.ok) return fn(r.error as { type: E; cause?: unknown });

	return r as AsyncOk<T>;
};

/**
 * Settle with `Timeout` when the operation does not finish within `ms`.
 *
 * A timeout settles the *returned* Async value. It does not stop the
 * underlying operation: promises are eager once created, so work already in
 * flight continues. Use `abortable` with a real `AbortSignal` when the
 * operation supports cancellation.
 */
const withTimeout = async <T, E extends string>(
	a: Async<T, E>,

	ms: number,
): Async<T, E | "Timeout"> => {

	let timer: ReturnType<typeof setTimeout> | undefined;

	const timeout = new Promise<AsyncErr<"Timeout">>((resolve) => {
		timer = setTimeout(
			() => resolve(fail("Timeout", `timed out after ${ms}ms`)),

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

/**
 * Settle with `Aborted` when `signal` fires.
 *
 * This is cancellation *of the wait*, not of the underlying work: a caller
 * that owns an operation supporting `AbortSignal` must pass the same signal
 * into it.
 */
const abortable = async <T, E extends string>(
	a: Async<T, E>,

	signal: AbortSignal,
): Async<T, E | "Aborted"> => {

	if (signal.aborted)

		return fail(
			"Aborted",

			"signal was already aborted",
		) as AsyncErr<"Aborted">;

	let OnAbort: (() => void) | undefined;

	const Aborted = new Promise<AsyncErr<"Aborted">>((resolve) => {
		OnAbort = () => resolve(fail("Aborted", "signal aborted"));

		signal.addEventListener("abort", OnAbort, { once: true });
	});

	try {
		return (await Promise.race([a, Aborted])) as Async<T, E | "Aborted">;
	} finally {
		if (OnAbort !== undefined) signal.removeEventListener("abort", OnAbort);
	}
};

const sleep = (ms: number): Promise<void> =>
	new Promise((resolve) => setTimeout(resolve, ms));

export const Async = {

	succeed,

	fail,

	void: voidOk,

	from,

	try: tryFn,

	map,

	flatMap,

	catch: catchError,

	timeout: withTimeout,

	abortable,

	sleep,
} as const;
