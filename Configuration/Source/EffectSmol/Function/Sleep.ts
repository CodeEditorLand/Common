/**
 * # Common/Configuration/Source/EffectSmol/Function/Sleep.ts: waits for `ms` milliseconds on the injected `Clock`.
 *
 * @module Common/Configuration/EffectSmol/Function/Sleep
 */

import {
	Sleep as ClockSleep,
	SystemClock,
	type Clock,
} from "../../../../TypeScript/Function/Clock.js";

/**
 * Resolves after `ms` milliseconds, scheduled through the shared `Clock` owner
 * (second argument, default `SystemClock`); a test injects `CreateManualClock`
 * and advances it instead of sleeping on the host timer.
 */
export default async (
	ms: number,

	Clock: Clock = SystemClock,
): Promise<void> => {

	await ClockSleep(Clock, ms);
};
