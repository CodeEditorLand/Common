/**
 * # Common/Configuration/Source/Errors.ts: tagged discriminated-union error factories.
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

export type Tagged<
	E extends string,

	R extends Record<string, unknown> = Record<string, unknown>,

> = {

	readonly type: E;

	readonly cause?: unknown;
} & R;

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
export type UnhandledError = Tagged<"UnhandledError", { message: string }>;

export type TimeoutError = Tagged<"Timeout", { ms: number }>;

export type NotFoundError = Tagged<"NotFound", { id?: string }>;

export type StateLockPoisoned = Tagged<
	"StateLockPoisoned",

	{ context: string }

>;

export const Errors = {

	notFound: (id?: string): NotFoundError => makeError("NotFound", { id }),

	stateLockPoisoned: (context: string): StateLockPoisoned =>
		makeError("StateLockPoisoned", { context }),

	timeout: (ms: number): TimeoutError => makeError("Timeout", { ms }),

	unhandled: (message: string, cause?: unknown): UnhandledError =>
		makeError("UnhandledError", { cause, message }),
} as const;
