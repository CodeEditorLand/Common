/**
 * # Common/tests/TransportPolicy.test.ts: generated transport policy table tests.
 *
 * @module Common/tests/TransportPolicy
 *
 * ## Contract
 *
 * - `CARRIER_POLICIES` carries one row per carrier and `ResolveCarrier`
 *   returns the matching framing, correlation, cancellation, error,
 *   backpressure and coalescing policy.
 * - `ENVELOPE_FIELDS` carries the Tauri, WebSocket, gRPC and IPC wire field
 *   names; opaque carriers declare none.
 * - `COALESCING_POLICIES` carries the three bounded renderer channels with
 *   the shared merge window and flush ceilings.
 * - `CHANNEL_POLICIES` carries every channel wire once and `ResolveChannel`
 *   resolves the Tauri IPC policy.
 * - The limit constants keep the authored framing, queue and coalescing
 *   values.
 *
 * ## Limits
 *
 * - Static table only; does not open a socket, port or Tauri channel.
 */

import { describe, expect, it } from "vitest";

import {
	Backpressure,
	CARRIER_POLICIES,
	CHANNEL_POLICIES,
	COALESCING_POLICIES,
	Carrier,
	Cancellation,
	Coalescing,
	Correlation,
	ENVELOPE_FIELDS,
	ErrorShape,
	FieldRole,
	Framing,
	GRPC_FRAME_FLAG_END_STREAM,
	GRPC_FRAME_FLAG_MESSAGE,
	GRPC_FRAME_FLAG_TRAILERS,
	GRPC_FRAME_HEADER_BYTES,
	GRPC_FRAME_LENGTH_BYTES,
	GRPC_FRAME_LENGTH_OFFSET,
	GRPC_MAX_MESSAGE_BYTES,
	GRPC_NOTIFICATION_QUEUE_CAPACITY,
	GRPC_SINK_CAPACITY,
	LENGTH_PREFIX_HEADER_BYTES,
	ResolveCarrier,
	ResolveChannel,
	ResolveCoalescing,
	ResolveField,
	TAURI_COALESCE_CAPACITY,
	TAURI_COALESCE_MAX_BYTES,
	TAURI_COALESCE_MAX_ITEMS,
	TAURI_COALESCE_WINDOW_MILLISECONDS,
	TAURI_OUTBOUND_QUEUE_CAPACITY,
} from "../TypeScript/Generated/TransportPolicy.js";

describe("TransportPolicy", () => {
	it("carries one policy row per carrier", () => {
		expect(CARRIER_POLICIES).toHaveLength(6);

		expect(new Set(CARRIER_POLICIES.map((Row) => Row.Carrier)).size).toBe(
			CARRIER_POLICIES.length,
		);

		const GRPC = ResolveCarrier(Carrier.gRPC);

		expect(GRPC.Framing).toBe(Framing.GRPCLengthPrefixed);

		expect(GRPC.Correlation).toBe(Correlation.RequestIdentifier);

		expect(GRPC.Cancellation).toBe(Cancellation.GRPCCancel);

		expect(GRPC.ErrorShape).toBe(ErrorShape.RPCError);

		expect(GRPC.Backpressure).toBe(Backpressure.Bounded);

		expect(GRPC.Capacity).toBe(1024);

		expect(GRPC.Coalescing).toBe(Coalescing.Bounded);

		const TAURI = ResolveCarrier(Carrier.TauriIPC);

		expect(TAURI.Correlation).toBe(Correlation.CorrelationID);

		expect(TAURI.Cancellation).toBe(Cancellation.TauriCancelEnvelope);

		expect(TAURI.Backpressure).toBe(Backpressure.DropOldest);

		expect(TAURI.Capacity).toBe(1024);
	});

	it("declares the envelope fields and opaque carriers", () => {
		expect(ENVELOPE_FIELDS.length).toBeGreaterThan(0);

		expect(ResolveField(Carrier.gRPC, FieldRole.Request)?.Field).toBe(
			"request",
		);

		expect(
			ResolveField(Carrier.TauriIPC, FieldRole.Correlation)?.Field,
		).toBe("correlationID");

		expect(
			ResolveField(Carrier.TauriIPC, FieldRole.CancelCorrelation)
				?.Field,
		).toBe("CorrelationID");

		expect(
			ResolveField(Carrier.WebSocket, FieldRole.Correlation)?.Field,
		).toBe("id");

		expect(
			ResolveField(Carrier.MessagePort, FieldRole.Correlation),
		).toBeUndefined();

		expect(
			ResolveField(Carrier.Stdio, FieldRole.Correlation),
		).toBeUndefined();
	});

	it("carries the coalescable renderer channels", () => {
		expect(COALESCING_POLICIES).toHaveLength(2);

		for (const Channel of [
			"sky://decorations/changed",

			"sky://diagnostics/changed",
		]) {
			const Row = ResolveCoalescing(Channel);

			expect(Row?.Mode).toBe(Coalescing.MergeByKey);

			expect(Row?.Capacity).toBe(4096);

			expect(Row?.WindowMilliseconds).toBe(8);

			expect(Row?.MaxItems).toBe(4096);

			expect(Row?.MaxBytes).toBe(8 * 1024 * 1024);
		}

		expect(ResolveCoalescing("sky://scm/command")).toBeUndefined();

		expect(ResolveCoalescing("sky://not-coalescable")).toBeUndefined();
	});

	it("carries one policy row per channel wire", () => {
		expect(CHANNEL_POLICIES.length).toBeGreaterThan(0);

		expect(
			new Set(CHANNEL_POLICIES.map((Row) => Row.Wire)).size,
		).toBe(CHANNEL_POLICIES.length);

		const Row = ResolveChannel("file:readFile");

		expect(Row?.Carrier).toBe(Carrier.TauriIPC);

		expect(Row?.Backpressure).toBe(Backpressure.DropOldest);

		expect(Row?.Capacity).toBe(1024);

		expect(Row?.Coalescing).toBe(Coalescing.None);

		expect(ResolveChannel("missing:wire")).toBeUndefined();
	});

	it("keeps the authored limit constants", () => {
		expect(GRPC_FRAME_HEADER_BYTES).toBe(5);

		expect(GRPC_FRAME_LENGTH_OFFSET).toBe(1);

		expect(GRPC_FRAME_LENGTH_BYTES).toBe(4);

		expect(GRPC_FRAME_FLAG_MESSAGE).toBe(0);

		expect(GRPC_FRAME_FLAG_TRAILERS).toBe(0x80);

		expect(GRPC_FRAME_FLAG_END_STREAM).toBe(2);

		expect(LENGTH_PREFIX_HEADER_BYTES).toBe(4);

		expect(GRPC_SINK_CAPACITY).toBe(1024);

		expect(GRPC_MAX_MESSAGE_BYTES).toBe(4 * 1024 * 1024);

		expect(GRPC_NOTIFICATION_QUEUE_CAPACITY).toBe(1024);

		expect(TAURI_OUTBOUND_QUEUE_CAPACITY).toBe(1024);

		expect(TAURI_COALESCE_CAPACITY).toBe(4096);

		expect(TAURI_COALESCE_WINDOW_MILLISECONDS).toBe(8);

		expect(TAURI_COALESCE_MAX_ITEMS).toBe(4096);

		expect(TAURI_COALESCE_MAX_BYTES).toBe(8 * 1024 * 1024);
	});
});
