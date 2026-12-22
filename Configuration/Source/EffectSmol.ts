/**
 * # Common/Configuration/Source/EffectSmol.ts: dependency-free `Async` result primitives.
 *
 * @module Common/Configuration/EffectSmol
 *
 * ## Contract
 *
 * - `Async<T, E>` = `Promise<AsyncOk<T> | AsyncErr<E>>`; `AsyncErr` carries `ok: false` and `error: { type, cause? }`.
 * - `Async.succeed(value) -> AsyncOk<T>`, `Async.fail(type, cause?) -> AsyncErr<E>`, `Async.void -> AsyncOk<void>`.
 * - `Async.from(() => Promise<T>) -> Async<T>` and `Async.try(() => T) -> Async<T>`: catch throws as `AsyncErr<"UnhandledError">`.
 * - `Async.map`, `Async.flatMap`, `Async.catch`: transform the ok value, chain async results, or recover from an error.
 * - `Async.timeout(a, ms) -> Async<T, E | "Timeout">`: races `a` against a timer and clears the timer on both paths.
 * - `Async.abortable(a, signal) -> Async<T, E | "Aborted">`: settles `Aborted` immediately when already aborted, else races an `abort` listener and removes it in `finally`.
 * - `Async.sleep(ms) -> Promise<void>`.
 * - `MUST NOT` depend on any package; failures are values, not exceptions.
 *
 * ## Limits
 *
 * - `timeout` and `abortable` settle only the returned value; they do not cancel work in flight or pass the signal into the operation.
 * - `catch` callback must return `Async<T>` with the default error type, so it cannot preserve a narrower `E`.
 * - `map`, `flatMap`, and `catch` do not convert exceptions thrown synchronously by their callback into `AsyncErr`; the returned promise rejects.
 * - Does not provide fibers, scopes, schedules, retries, or structured concurrency.
 */

// ──────────────────────────────────────────────
// Async value types (replace Effect<T, E>)
// ──────────────────────────────────────────────

/** Successful `Async` value carrying `ok: true` and `value`. */
export type AsyncOk<T> = { readonly ok: true; readonly value: T };

/** Failed `Async` value carrying `ok: false` and a tagged error. */
export type AsyncErr<E extends string = string> = {

	readonly ok: false;

	readonly error: { readonly type: E; readonly cause?: unknown };
};

/** Promise of an `AsyncOk<T>` or `AsyncErr<E>`; failures are values. */
export type Async<T, E extends string = string> = Promise<
	AsyncOk<T> | AsyncErr<E>
>;

// ──────────────────────────────────────────────
// Async namespace - mirrors Effect API surface
// ──────────────────────────────────────────────

const succeed = <T>(value: T): AsyncOk<T> => ({ ok: true, value }) as const;

const fail = <E extends string>(type: E, cause?: unknown): AsyncErr<E> =>
	({ error: { cause, type }, ok: false }) as const;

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

/** Result-shaped async helpers: constructors, transforms, timeout, cancellation, and sleep. */
export const Async = {

	abortable,

	catch: catchError,

	fail,

	flatMap,

	from,

	map,

	sleep,

	succeed,

	timeout: withTimeout,

	try: tryFn,

	void: voidOk,
} as const;
