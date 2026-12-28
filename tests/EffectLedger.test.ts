/**
 * # Common/tests/EffectLedger.test.ts: runtime user-visible effect ledger and double-effect detector tests.
 *
 * @module Common/tests/EffectLedger
 *
 * ## Contract
 *
 * - `RecordEffect` merges identical `(kind, requestId, id)` records into one
 *   entry with a count, and keeps different targets as separate entries.
 * - `SnapshotEffectLedger` reports `land.effect-ledger/1` entries, aggregated
 *   counters, `count > 1` duplicates and evictions.
 * - `EffectLedgerViolations` reports `count-not-one` for any counter whose
 *   total is not one and `duplicate-id` for every merged duplicate.
 * - The conformance mirror is created only when `__LAND_CONFORMANCE__` exists
 *   or `__LAND_CONFORMANCE_ENABLED__ === true`; Toast/Dialog/CommandExecuted
 *   records append to `notifications`/`dialogs`/`commands` with `requestId`
 *   and `kind`, and `commands` carries `command`/`commandId`.
 * - `ClearEffectLedger` resets entries, evictions and the mirrored arrays.
 * - The ledger is bounded at `EffectLedgerCapacity` entries.
 *
 * ## Limits
 *
 * - In-memory only; no process, DOM or Mountain dependency.
 */

import { afterEach, describe, expect, it } from "vitest";

import {
	ClearEffectLedger,
	CountEffect,
	EffectKinds,
	EffectLedgerCapacity,
	EffectLedgerSchema,
	EffectLedgerViolations,
	InstallEffectLedger,
	RecordEffect,
	SnapshotEffectLedger,
} from "../TypeScript/Function/EffectLedger.js";

const Root = globalThis as any;

const Reset = (): void => {
	ClearEffectLedger();

	delete Root.__LAND_CONFORMANCE__;

	delete Root.__LAND_CONFORMANCE_ENABLED__;
};

afterEach(Reset);

describe("EffectLedger", () => {
	it("records one effect once and reports no violations", () => {
		RecordEffect("Toast", { requestId: "r1", id: "toast-1" });

		expect(CountEffect("Toast", "r1")).toBe(1);

		const Snapshot = SnapshotEffectLedger();

		expect(Snapshot.schema).toBe(EffectLedgerSchema);

		expect(Snapshot.entries).toHaveLength(1);

		expect(Snapshot.entries[0]).toMatchObject({
			kind: "Toast",

			requestId: "r1",

			id: "toast-1",

			count: 1,
		});

		expect(Snapshot.counters).toEqual([
			{ kind: "Toast", requestId: "r1", count: 1 },
		]);

		expect(Snapshot.duplicates).toEqual([]);

		expect(EffectLedgerViolations()).toEqual([]);
	});

	it("flags an identical duplicate with a count and both violation reasons", () => {
		RecordEffect("Dialog", { requestId: "r2", id: "dialog-1" });

		RecordEffect("Dialog", { requestId: "r2", id: "dialog-1" });

		expect(CountEffect("Dialog", "r2")).toBe(2);

		const Snapshot = SnapshotEffectLedger();

		expect(Snapshot.entries).toHaveLength(1);

		expect(Snapshot.entries[0].count).toBe(2);

		expect(Snapshot.duplicates).toEqual([
			{ kind: "Dialog", requestId: "r2", id: "dialog-1", count: 2 },
		]);

		const Violations = EffectLedgerViolations();

		expect(Violations.some((Each) => Each.reason === "count-not-one")).toBe(
			true,
		);

		expect(Violations.some((Each) => Each.reason === "duplicate-id")).toBe(
			true,
		);
	});

	it("flags two different targets for one request as a non-one counter", () => {
		RecordEffect("Toast", { requestId: "r3", id: "toast-a" });

		RecordEffect("Toast", { requestId: "r3", id: "toast-b" });

		const Snapshot = SnapshotEffectLedger();

		expect(Snapshot.entries).toHaveLength(2);

		expect(Snapshot.counters).toEqual([
			{ kind: "Toast", requestId: "r3", count: 2 },
		]);

		expect(EffectLedgerViolations()).toEqual([
			{
				kind: "Toast",

				requestId: "r3",

				count: 2,

				reason: "count-not-one",
			},
		]);
	});

	it("mirrors conformance arrays only when the mirror is enabled", () => {
		RecordEffect("Toast", {
			requestId: "r4",

			id: "toast-4",

			message: "LAND_CONFORMANCE_TOAST",
		});

		expect(Root.__LAND_CONFORMANCE__).toBeUndefined();

		Root.__LAND_CONFORMANCE_ENABLED__ = true;

		InstallEffectLedger();

		RecordEffect("Toast", {
			requestId: "r4",

			id: "toast-4",

			message: "LAND_CONFORMANCE_TOAST",
		});

		RecordEffect("Dialog", {
			requestId: "r5",

			id: "dialog-5",

			title: "LAND_CONFORMANCE_DIALOG",
		});

		RecordEffect("CommandExecuted", { requestId: "r6", id: "prettier.format" });

		const Mirror = Root.__LAND_CONFORMANCE__;

		expect(Mirror.notifications).toHaveLength(1);

		expect(Mirror.notifications[0]).toMatchObject({
			kind: "Toast",

			requestId: "r4",

			id: "toast-4",

			message: "LAND_CONFORMANCE_TOAST",
		});

		expect(Mirror.dialogs).toHaveLength(1);

		expect(Mirror.dialogs[0]).toMatchObject({
			kind: "Dialog",

			requestId: "r5",

			title: "LAND_CONFORMANCE_DIALOG",
		});

		expect(Mirror.commands).toHaveLength(1);

		expect(Mirror.commands[0]).toMatchObject({
			kind: "CommandExecuted",

			requestId: "r6",

			command: "prettier.format",

			commandId: "prettier.format",
		});

		expect(Mirror.effects.entries).toBe(
			(Root.__LAND_EFFECT_LEDGER__ as any).entries,
		);

		ClearEffectLedger();

		expect(Mirror.notifications).toEqual([]);

		expect(Mirror.dialogs).toEqual([]);

		expect(Mirror.commands).toEqual([]);

		expect(Mirror.effects.entries).toEqual([]);
	});

	it("stays bounded and counts evictions", () => {
		for (let Index = 0; Index < EffectLedgerCapacity + 3; Index += 1) {
			RecordEffect("ProviderRegistered", {
				requestId: `provider-${Index}`,

				id: `handle-${Index}`,
			});
		}

		const Snapshot = SnapshotEffectLedger();

		expect(Snapshot.entries).toHaveLength(EffectLedgerCapacity);

		expect(Snapshot.evicted).toBe(3);

		expect(CountEffect("ProviderRegistered", "provider-0")).toBe(0);

		expect(
			CountEffect(
				"ProviderRegistered",
				`provider-${EffectLedgerCapacity + 2}`,
			),
		).toBe(1);
	});

	it("keeps the closed kind table and falls back to an uncorrelated key", () => {
		expect(EffectKinds).toEqual([
			"EditApplied",

			"WorkspaceEdit",

			"Dialog",

			"Toast",

			"CommandExecuted",

			"FileStaged",

			"ProviderRegistered",
		]);

		RecordEffect("FileStaged", {});

		const Snapshot = SnapshotEffectLedger();

		expect(Snapshot.entries[0]).toMatchObject({
			kind: "FileStaged",

			requestId: "uncorrelated",

			id: "uncorrelated",
		});

		RecordEffect("NotAKind" as any, { requestId: "ignored" });

		expect(SnapshotEffectLedger().entries).toHaveLength(1);
	});
});
