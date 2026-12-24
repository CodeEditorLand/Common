/**
 * # Common/Configuration/Source/EffectSmol/Function/Sleep.ts: waits for `ms` milliseconds.
 *
 * @module Common/Configuration/EffectSmol/Function/Sleep
 */

/** Resolves after `ms` milliseconds. */
export default (ms: number): Promise<void> =>
	new Promise((resolve) => setTimeout(resolve, ms));
