/**
 * # Common/TypeScript/Function/EmitCancel.ts: one fire-and-forget Mountain `Cancel` envelope owner.
 *
 * @module Function/EmitCancel
 *
 * ## Contract
 *
 * - `EmitCancel(Invoke, Channel, CorrelationID, Reason[, Clock]) -> void` sends
 *   `MountainIPCReceiveMessage` with `{ message: { channel, data: {
 *   CorrelationID, Kind: "Cancel", Reason, Type: "cancel" }, sender,
 *   timestamp } }` and returns immediately; `timestamp` is `Clock.WallMillis()`
 *   (wall-clock epoch milliseconds) from the injected `Clock`, defaulting to
 *   `SystemClock`.
 * - `MUST` never await the invoke, never throw when the invoke rejects and
 *   never throw when the invoke throws synchronously.
 * - `Channel` scopes Mountain's tombstone registry (`wind` or `sky`); each
 *   Element binds only its own channel and does not keep a local envelope copy.
 *
 * ## Limits
 *
 * - Mountain's acknowledgement is not observed; the caller's promise settles
 *   locally.
 * - The timestamp is read from the clock at envelope construction; tests
 *   inject `CreateManualClock` for deterministic timestamps.
 */

import { SystemClock, type Clock } from "./Clock.js";

/** Tauri invoke signature the envelope needs. */
export type CancelInvoke = (
	Command: string,
	Args?: Record<string, unknown>,
) => Promise<unknown>;

/** Tauri command that carries an envelope, including a cancel. */
export const CancelCommand = "MountainIPCReceiveMessage";

/** Send a fire-and-forget `Cancel` envelope for `CorrelationID`. */
export const EmitCancel = (
	Invoke: CancelInvoke,
	Channel: string,
	CorrelationID: string,
	Reason: string,
	Clock: Clock = SystemClock,
): void => {
	try {
		void Invoke(CancelCommand, {
			message: {
				channel: Channel,

				data: {
					CorrelationID: CorrelationID,

					Kind: "Cancel",

					Reason,

					Type: "cancel",
				},

				sender: Channel,

				timestamp: Clock.WallMillis(),
			},
		}).catch(() => {});
	} catch {}
};
