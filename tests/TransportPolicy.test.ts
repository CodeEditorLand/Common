/**
 * # Common/tests/TransportPolicy.test.ts: generated transport policy table tests.
 *
 * @module Common/tests/TransportPolicy
 *
 * ## Contract
 *
 * - `TRANSPORT_CARRIER_POLICIES` carries one row per carrier and `ResolveTransportCarrier`
 *   returns the matching framing, correlation, cancellation, error,
 *   backpressure and coalescing policy.
 * - `ENVELOPE_FIELDS` carries the Tauri, WebSocket, gRPC and IPC wire field
 *   names; opaque carriers declare none.
 * - `COALESCING_POLICIES` carries the ten bounded renderer channels
 *   (decorations, diagnostics, configuration and the seven status-bar
 *   mutations) with the shared merge window and flush ceilings.
 * - `CHANNEL_POLICIES` carries every channel wire once and `ResolveChannel`
 *   resolves the Tauri IPC policy.
 * - The limit constants keep the authored framing, queue, coalescing and Mist
 *   reconnect schedule values.
 * - The carrier policy enums, compact positional-column rows and resolvers
 *   live in the generated `TransportPolicy/Policy.ts` module; the main
 *   `TransportPolicy.ts` projection re-exports the same bindings and keeps
 *   `CHANNEL_POLICIES`.
 * - The scalar constants live in the compact generated
 *   `TransportPolicy/Constants.ts` module; the policy projection re-exports
 *   the same bindings for existing consumers.
 *
 * ## Limits
 *
 * - Static table only; does not open a socket, port or Tauri channel.
 */

import { describe, expect, it } from "vitest";

import {
	CHANNEL_POLICIES,
	Backpressure as PolicyBackpressure,
	COALESCING_POLICIES as PolicyCoalescingPolicies,
	ENVELOPE_FIELDS as PolicyEnvelopeFields,
	LENGTH_PREFIX_HEADER_BYTES as PolicyLengthPrefixHeaderBytes,
	ResolveCoalescing as PolicyResolveCoalescing,
	ResolveField as PolicyResolveField,
	ResolveTransportCarrier as PolicyResolveTransportCarrier,
	TransportCarrier as PolicyTransportCarrier,
	TRANSPORT_CARRIER_POLICIES as PolicyTransportCarrierPolicies,
	ResolveChannel,
} from "../TypeScript/Generated/TransportPolicy.js";
import {
	gRPC_FRAME_FLAG_END_STREAM,
	gRPC_FRAME_FLAG_MESSAGE,
	gRPC_FRAME_FLAG_TRAILERS,
	gRPC_FRAME_HEADER_BYTES,
	gRPC_FRAME_LENGTH_BYTES,
	gRPC_FRAME_LENGTH_OFFSET,
	gRPC_MAX_MESSAGE_BYTES,
	gRPC_NOTIFICATION_QUEUE_CAPACITY,
	gRPC_SINK_CAPACITY,
	LENGTH_PREFIX_HEADER_BYTES,
	MIST_RECONNECT_BACKOFF_STEPS_MILLISECONDS,
	TAURI_COALESCE_CAPACITY,
	TAURI_COALESCE_MAX_BYTES,
	TAURI_COALESCE_MAX_ITEMS,
	TAURI_COALESCE_WINDOW_MILLISECONDS,
	TAURI_OUTBOUND_QUEUE_CAPACITY,
} from "../TypeScript/Generated/TransportPolicy/Constants.js";
import {
	Backpressure,
	Cancellation,
	Coalescing,
	COALESCING_POLICIES,
	Correlation,
	ENVELOPE_FIELDS,
	ErrorShape,
	FieldRole,
	Framing,
	ResolveCoalescing,
	ResolveField,
	ResolveTransportCarrier,
	TRANSPORT_CARRIER_POLICIES,
	TransportCarrier,
} from "../TypeScript/Generated/TransportPolicy/Policy.js";

describe("TransportPolicy", () => {
	it("carries one policy row per carrier", () => {
		expect(TRANSPORT_CARRIER_POLICIES).toHaveLength(6);

		expect(
			new Set(
				TRANSPORT_CARRIER_POLICIES.map((Row) => Row.TransportCarrier),
			).size,
		).toBe(TRANSPORT_CARRIER_POLICIES.length);

		const gRPC = ResolveTransportCarrier(TransportCarrier.gRPC);

		expect(gRPC.Framing).toBe(Framing.gRPCLengthPrefixed);

		expect(gRPC.Correlation).toBe(Correlation.RequestIdentifier);

		expect(gRPC.Cancellation).toBe(Cancellation.gRPCCancel);

		expect(gRPC.ErrorShape).toBe(ErrorShape.RPCError);

		expect(gRPC.Backpressure).toBe(Backpressure.Bounded);

		expect(gRPC.Capacity).toBe(1024);

		expect(gRPC.Coalescing).toBe(Coalescing.Bounded);

		const TAURI = ResolveTransportCarrier(TransportCarrier.TauriIPC);

		expect(TAURI.Correlation).toBe(Correlation.CorrelationID);

		expect(TAURI.Cancellation).toBe(Cancellation.TauriCancelEnvelope);

		expect(TAURI.Backpressure).toBe(Backpressure.DropOldest);

		expect(TAURI.Capacity).toBe(1024);

		const SOCKET = ResolveTransportCarrier(TransportCarrier.WebSocket);

		expect(SOCKET.Backpressure).toBe(Backpressure.Bounded);

		expect(SOCKET.Capacity).toBe(4096);
	});

	it("declares the envelope fields and opaque carriers", () => {
		expect(ENVELOPE_FIELDS.length).toBeGreaterThan(0);

		expect(
			ResolveField(TransportCarrier.gRPC, FieldRole.Request)?.Field,
		).toBe("request");

		expect(
			ResolveField(TransportCarrier.TauriIPC, FieldRole.Correlation)
				?.Field,
		).toBe("correlationID");

		expect(
			ResolveField(TransportCarrier.TauriIPC, FieldRole.CancelCorrelation)
				?.Field,
		).toBe("CorrelationID");

		expect(
			ResolveField(TransportCarrier.WebSocket, FieldRole.Correlation)
				?.Field,
		).toBe("id");

		expect(
			ResolveField(TransportCarrier.MessagePort, FieldRole.Correlation),
		).toBeUndefined();

		expect(
			ResolveField(TransportCarrier.Stdio, FieldRole.Correlation),
		).toBeUndefined();

		expect(
			ResolveField(TransportCarrier.gRPC, FieldRole.Correlation),
		).toBeUndefined();

		expect(
			ResolveField(TransportCarrier.TauriIPC, FieldRole.Data),
		).toBeUndefined();
	});

	it("decodes the positional columns into the exported row shapes", () => {
		expect(Object.keys(TRANSPORT_CARRIER_POLICIES[0]!)).toEqual([
			"TransportCarrier",

			"Framing",

			"Envelope",

			"Correlation",

			"Cancellation",

			"ErrorShape",

			"Backpressure",

			"Capacity",

			"Coalescing",
		]);

		expect(Object.keys(ENVELOPE_FIELDS[0]!)).toEqual([
			"TransportCarrier",

			"Role",

			"Field",

			"Type",

			"Optional",
		]);

		expect(Object.keys(COALESCING_POLICIES[0]!)).toEqual([
			"Channel",

			"Mode",

			"Capacity",

			"WindowMilliseconds",

			"MaxItems",

			"MaxBytes",
		]);

		expect(ENVELOPE_FIELDS[0]!.Optional).toBe(true);

		expect(
			ENVELOPE_FIELDS.find(
				(Row) =>
					Row.TransportCarrier === TransportCarrier.gRPC &&
					Row.Role === FieldRole.Method,
			)?.Optional,
		).toBe(false);

		expect(COALESCING_POLICIES[0]!.Channel).toBe(
			"sky://decorations/changed",
		);
	});

	it("carries the coalescable renderer channels", () => {
		expect(COALESCING_POLICIES).toHaveLength(10);

		for (const Channel of [
			"sky://decorations/changed",

			"sky://diagnostics/changed",

			"sky://configuration/changed",

			"sky://statusbar/create",

			"sky://statusbar/set-entry",

			"sky://statusbar/update",

			"sky://statusbar/dispose",

			"sky://statusbar/dispose-entry",

			"sky://statusbar/set-message",

			"sky://statusbar/dispose-message",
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

		expect(new Set(CHANNEL_POLICIES.map((Row) => Row.Wire)).size).toBe(
			CHANNEL_POLICIES.length,
		);

		const Row = ResolveChannel("file:readFile");

		expect(Row?.TransportCarrier).toBe(TransportCarrier.TauriIPC);

		expect(Row?.Backpressure).toBe(Backpressure.DropOldest);

		expect(Row?.Capacity).toBe(1024);

		expect(Row?.Coalescing).toBe(Coalescing.None);

		expect(ResolveChannel("missing:wire")).toBeUndefined();
	});

	it("keeps the authored limit constants", () => {
		expect(gRPC_FRAME_HEADER_BYTES).toBe(5);

		expect(gRPC_FRAME_LENGTH_OFFSET).toBe(1);

		expect(gRPC_FRAME_LENGTH_BYTES).toBe(4);

		expect(gRPC_FRAME_FLAG_MESSAGE).toBe(0);

		expect(gRPC_FRAME_FLAG_TRAILERS).toBe(0x80);

		expect(gRPC_FRAME_FLAG_END_STREAM).toBe(2);

		expect(LENGTH_PREFIX_HEADER_BYTES).toBe(4);

		expect(gRPC_SINK_CAPACITY).toBe(1024);

		expect(gRPC_MAX_MESSAGE_BYTES).toBe(4 * 1024 * 1024);

		expect(gRPC_NOTIFICATION_QUEUE_CAPACITY).toBe(1024);

		expect(TAURI_OUTBOUND_QUEUE_CAPACITY).toBe(1024);

		expect(TAURI_COALESCE_CAPACITY).toBe(4096);

		expect(TAURI_COALESCE_WINDOW_MILLISECONDS).toBe(8);

		expect(TAURI_COALESCE_MAX_ITEMS).toBe(4096);

		expect(TAURI_COALESCE_MAX_BYTES).toBe(8 * 1024 * 1024);

		expect(MIST_RECONNECT_BACKOFF_STEPS_MILLISECONDS).toEqual([
			100, 200, 400, 1_000, 2_000, 5_000,
		]);
	});

	it("re-exports the compact scalar constants module from the policy projection", () => {
		expect(PolicyLengthPrefixHeaderBytes).toBe(LENGTH_PREFIX_HEADER_BYTES);
	});

	it("re-exports the compact carrier policy module from the policy projection", () => {
		expect(PolicyBackpressure).toBe(Backpressure);

		expect(PolicyTransportCarrier).toBe(TransportCarrier);

		expect(PolicyTransportCarrierPolicies).toBe(TRANSPORT_CARRIER_POLICIES);

		expect(PolicyCoalescingPolicies).toBe(COALESCING_POLICIES);

		expect(PolicyEnvelopeFields).toBe(ENVELOPE_FIELDS);

		expect(PolicyResolveTransportCarrier).toBe(ResolveTransportCarrier);

		expect(PolicyResolveCoalescing).toBe(ResolveCoalescing);

		expect(PolicyResolveField).toBe(ResolveField);
	});
});
