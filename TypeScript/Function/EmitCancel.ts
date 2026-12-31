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
 * - A rejected or synchronously thrown invoke is recorded through the shared
 *   `RecordDiagnostic` owner as `DiagnosticEvent.WindCancelFailed` with
 *   `Channel`, `FailureName` and `Source` fields; the caller is still never
 *   interrupted.
 * - `Channel` scopes Mountain's tombstone registry (`wind` or `sky`); each
 *   Element binds only its own channel and does not keep a local envelope copy.
 *
 * ## Limits
 *
 * - Mountain's acknowledgement is not observed; the caller's promise settles
 *   locally.
 * - The timestamp is read from the clock at envelope construction; tests
 *   inject `CreateManualClock` for deterministic timestamps.
 * - Atom classification: `CancelInvoke` is a callback signature atom; the
 *   fire-and-forget envelope is a wire DTO, not a Container row.
 */

import {
	TAURI_CANCEL_CORRELATION_FIELD,
	TAURI_CANCEL_KIND,
	TAURI_CANCEL_KIND_FIELD,
	TAURI_CANCEL_REASON_FIELD,
	TAURI_CANCEL_TYPE,
	TAURI_CANCEL_TYPE_FIELD,
	TAURI_RECEIVE_COMMAND,
} from "../Generated/TransportPolicy/Constants.js";

import { SystemClock, type Clock } from "./Clock.js";

import RecordDiagnostic, { DiagnosticEvent } from "./RecordDiagnostic.js";

/** Tauri invoke signature the envelope needs. */
export type CancelInvoke = (
	Command: string,

	Args?: Record<string, unknown>,
) => Promise<unknown>;

/** Tauri command that carries an envelope, including a cancel. */
export const CancelCommand = TAURI_RECEIVE_COMMAND;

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
					[TAURI_CANCEL_CORRELATION_FIELD]: CorrelationID,

					[TAURI_CANCEL_KIND_FIELD]: TAURI_CANCEL_KIND,

					[TAURI_CANCEL_REASON_FIELD]: Reason,

					[TAURI_CANCEL_TYPE_FIELD]: TAURI_CANCEL_TYPE,
				},

				sender: Channel,

				timestamp: Clock.WallMillis(),
			},
		}).catch((Failure: unknown) => {
			RecordDiagnostic(
				DiagnosticEvent.WindCancelFailed,

				Failure instanceof Error ? Failure.message : String(Failure),

				{
					Channel,
					FailureName:
						Failure instanceof Error
							? Failure.name
							: typeof Failure,
					Source: "EmitCancel.ts:Invoke",
				},
			);
		});
	} catch (Failure) {
		RecordDiagnostic(
			DiagnosticEvent.WindCancelFailed,

			Failure instanceof Error ? Failure.message : String(Failure),

			{
				Channel,
				FailureName:
					Failure instanceof Error ? Failure.name : typeof Failure,
				Source: "EmitCancel.ts:InvokeSync",
			},
		);
	}
};
