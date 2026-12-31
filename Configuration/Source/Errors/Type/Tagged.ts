/**
 * # Common/Configuration/Source/Errors/Type/Tagged.ts: result shape discriminated by `type`.
 *
 * @module Common/Configuration/Errors/Type/Tagged
 */

/** Result shape discriminated by `type`; callers narrow on `error.type`. */
type TypeTagged<
	E extends string,
	R extends Record<string, unknown> = Record<string, unknown>,
> = {
	readonly type: E;

	readonly cause?: unknown;
} & R;

export type { TypeTagged as default };
