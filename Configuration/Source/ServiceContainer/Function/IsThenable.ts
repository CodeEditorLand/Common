/**
 * # Common/Configuration/Source/ServiceContainer/Function/IsThenable.ts: detects a thenable without calling it.
 *
 * @module Common/Configuration/ServiceContainer/Function/IsThenable
 */

/** A thenable, without calling it. */
export default (value: unknown): boolean =>
	(typeof value === "object" || typeof value === "function") &&
	value !== null &&
	typeof (value as { then?: unknown }).then === "function";
