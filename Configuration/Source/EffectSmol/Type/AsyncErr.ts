/**
 * # Common/Configuration/Source/EffectSmol/Type/AsyncErr.ts: failed `Async` value carrying `ok: false` and a tagged error.
 *
 * @module Common/Configuration/EffectSmol/Type/AsyncErr
 */

/** Failed `Async` value carrying `ok: false` and a tagged error. */
type AsyncError<E extends string = string> = {
	readonly ok: false;

	readonly error: { readonly type: E; readonly cause?: unknown };
};

export type { AsyncError as default };
