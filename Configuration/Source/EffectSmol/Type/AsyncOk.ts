/**
 * # Common/Configuration/Source/EffectSmol/Type/AsyncOk.ts: successful `Async` value carrying `ok: true` and `value`.
 *
 * @module Common/Configuration/EffectSmol/Type/AsyncOk
 */

/** Successful `Async` value carrying `ok: true` and `value`. */
type TypeAsyncOk<T> = { readonly ok: true; readonly value: T };

export type { TypeAsyncOk as default };
