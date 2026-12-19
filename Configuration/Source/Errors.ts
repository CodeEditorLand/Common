/**
 * # Common/Configuration/Source/Errors.ts: tagged discriminated-union error factories.
 *
 * @module Common/Configuration/Errors
 *
 * ## Contract
 *
 * - `makeError<E, R>(type, extra?) -> Tagged<E, R>`: returns `{ type, ...extra }`; errors are plain objects, not classes.
 * - `Errors.notFound(id?)`, `Errors.timeout(ms)`, `Errors.stateLockPoisoned(context)`, `Errors.unhandled(message, cause?)` return the matching `Tagged` shapes.
 * - Callers MUST discriminate on `error.type` (mechanism: literal `type` in each `Tagged` variant).
 *
 * ## Limits
 *
 * - Does not validate `extra` at runtime; the cast in `makeError` trusts `R`.
 * - Does not capture stacks, subclass `Error`, or pass `instanceof Error`.
 * - `Tagged` is structural: any object with the matching `type` literal is assignable.
 */

/** Result shape discriminated by `type`; callers narrow on `error.type`. */
export type Tagged<
	E extends string,

	R extends Record<string, unknown> = Record<string, unknown>,

> = {

	readonly type: E;

	readonly cause?: unknown;
} & R;

/** Returns `{ type, ...extra }` as a plain tagged error object. */
export const makeError = <
	E extends string,

	R extends Record<string, unknown> = Record<string, unknown>,

>(
	type: E,

	extra?: R & { cause?: unknown },
): Tagged<E, R> =>
	({
		type,
		...extra,
	}) as Tagged<E, R>;

// Common error types used throughout Land
/** Tagged error carrying a message and optional cause. */
export type UnhandledError = Tagged<"UnhandledError", { message: string }>;

/** Tagged error carrying the timeout duration in milliseconds. */
export type TimeoutError = Tagged<"Timeout", { ms: number }>;

/** Tagged error carrying the missing identifier, when known. */
export type NotFoundError = Tagged<"NotFound", { id?: string }>;

/** Tagged error carrying the lock context string. */
export type StateLockPoisoned = Tagged<
	"StateLockPoisoned",

	{ context: string }

>;

/** Factories for the common tagged error variants. */
export const Errors = {

	notFound: (id?: string): NotFoundError => makeError("NotFound", { id }),

	stateLockPoisoned: (context: string): StateLockPoisoned =>
		makeError("StateLockPoisoned", { context }),

	timeout: (ms: number): TimeoutError => makeError("Timeout", { ms }),

	unhandled: (message: string, cause?: unknown): UnhandledError =>
		makeError("UnhandledError", { cause, message }),
} as const;
