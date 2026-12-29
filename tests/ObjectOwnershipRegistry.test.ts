/**
 * # Common/tests/ObjectOwnershipRegistry.test.ts: per-object ownership contract and TypeScript ledger tests.
 *
 * @module Common/tests/ObjectOwnershipRegistry
 *
 * ## Contract
 *
 * - The generated `ObjectOwnership` projection carries the eight family rows
 *   with unique symbols and DOM prefixes; key and DOM helpers round-trip and
 *   numeric handles reject non-decimal ids.
 * - `ObjectOwnershipRegistry` enforces one owner per object: exclusive
 *   `Register` refuses duplicates and counts them, `Upsert` replaces only the
 *   same owner, `Update`/`Dispose` require the owner, `DisposeOwner` removes
 *   only that owner's objects.
 * - `AttachDom` refuses a DOM handle already owned by another object and
 *   `AuditDom` reports orphans, missing handles and duplicate observed
 *   handles; the generated `AuditObjectOwnershipDomHandles` scopes the same
 *   audit to one family prefix.
 *
 * ## Limits
 *
 * - Pure in-memory contract and ledger only; does not start Mountain, Tauri or
 *   a webview and does not read the DOM.
 */

import { describe, expect, it } from "vitest";

import {
	AuditObjectOwnershipDomHandles,
	ObjectOwnershipDomId,
	ObjectOwnershipKey,
	ObjectOwnershipRowOf,
	ObjectOwnershipRows,
	ParseObjectOwnershipDomId,
	ValidateObjectOwnershipDomId,
} from "../TypeScript/Generated/ObjectOwnership.js";

import { ObjectOwnershipRegistry } from "../TypeScript/Function/ObjectOwnershipRegistry.js";

describe("ObjectOwnership contract", () => {
	it("carries eight unique family rows with unambiguous prefixes", () => {
		expect(ObjectOwnershipRows.length).toBe(8);

		expect(new Set(ObjectOwnershipRows.map((Row) => Row.Family)).size).toBe(
			8,
		);

		expect(new Set(ObjectOwnershipRows.map((Row) => Row.Symbol)).size).toBe(
			8,
		);

		expect(
			new Set(ObjectOwnershipRows.map((Row) => Row.DomPrefix)).size,
		).toBe(8);

		for (const Row of ObjectOwnershipRows) {
			expect(Row.RuntimeRegistries.length).toBeGreaterThan(0);

			expect(ObjectOwnershipRowOf(Row.Family)).toBe(Row);
		}
	});

	it("round-trips DOM handles and enforces numeric handle shape", () => {
		expect(ObjectOwnershipDomId("scm-provider", "0")).toBe("scm0");

		expect(ParseObjectOwnershipDomId("scm-provider", "scm0")).toBe("0");

		expect(
			ParseObjectOwnershipDomId("scm-provider", "status.foo"),
		).toBeUndefined();

		expect(ObjectOwnershipDomId("scm-provider", "abc")).toBeUndefined();

		expect(
			ValidateObjectOwnershipDomId("terminal", "12", "terminal-12"),
		).toBe(true);

		expect(
			ValidateObjectOwnershipDomId("terminal", "12", "terminal-13"),
		).toBe(false);

		expect(ObjectOwnershipKey("command", "workbench.action.save")).toBe(
			"command:workbench.action.save",
		);
	});

	it("audits family-scoped observed DOM handles", () => {
		const Audit = AuditObjectOwnershipDomHandles(
			"scm-provider",

			["scm0", "scm1"],

			["scm1", "scm1", "scm9", "terminal-1"],
		);

		expect(Audit.Orphans).toEqual(["scm9"]);

		expect(Audit.Missing).toEqual(["scm0"]);

		expect(Audit.Duplicates).toEqual(["scm1"]);
	});
});

describe("ObjectOwnershipRegistry", () => {
	it("refuses duplicate registrations and counts them", () => {
		const Ledger = new ObjectOwnershipRegistry();

		const First = Ledger.Register(
			"status-item",

			"entry-1",

			"extension:one",

			undefined,
		);

		expect(First.Ok).toBe(true);

		const Second = Ledger.Register(
			"status-item",

			"entry-1",

			"extension:two",

			undefined,
		);

		expect(Second.Ok).toBe(false);

		if (!Second.Ok) {
			expect(Second.Rejection.Kind).toBe("Duplicate");

			expect(Second.Rejection.Code).toBe("common.provider.registration");
		}

		expect(Ledger.Len()).toBe(1);

		expect(Ledger.Counters().Registrations).toBe(1);

		expect(Ledger.Counters().DuplicatesRefused).toBe(1);

		expect(Ledger.OwnerOf("status-item", "entry-1")).toBe("extension:one");
	});

	it("upserts only the same owner and updates/disposes only the owner", () => {
		const Ledger = new ObjectOwnershipRegistry<string>();

		Ledger.Register(
			"command",

			"workbench.action.save",

			"extension:one",

			"first",
		);

		const Updated = Ledger.Upsert(
			"command",

			"workbench.action.save",

			"extension:one",

			"second",
		);

		expect(Updated.Ok).toBe(true);

		expect(Ledger.Get("command", "workbench.action.save")?.Value).toBe(
			"second",
		);

		const Refused = Ledger.Upsert(
			"command",

			"workbench.action.save",

			"extension:two",

			"third",
		);

		expect(Refused.Ok).toBe(false);

		const WrongUpdate = Ledger.Update(
			"command",

			"workbench.action.save",

			"extension:two",

			"fourth",
		);

		expect(WrongUpdate.Ok).toBe(false);

		const WrongDispose = Ledger.Dispose(
			"command",

			"workbench.action.save",

			"extension:two",
		);

		expect(WrongDispose.Ok).toBe(false);

		expect(Ledger.Len()).toBe(1);

		const Removed = Ledger.Dispose(
			"command",

			"workbench.action.save",

			"extension:one",
		);

		expect(Removed.Ok).toBe(true);

		expect(Ledger.IsEmpty()).toBe(true);

		expect(
			Ledger.Dispose("command", "workbench.action.save", "extension:one")
				.Ok,
		).toBe(false);

		expect(Ledger.Counters().Disposals).toBe(1);
	});

	it("disposes only one owner's objects", () => {
		const Ledger = new ObjectOwnershipRegistry();

		Ledger.Register("terminal", "1", "extension:one", undefined);

		Ledger.Register("terminal", "2", "extension:one", undefined);

		Ledger.Register("terminal", "3", "extension:two", undefined);

		expect(Ledger.CountForOwner("extension:one")).toBe(2);

		expect(Ledger.DisposeOwner("extension:one")).toBe(2);

		expect(Ledger.Len()).toBe(1);

		expect(Ledger.OwnerOf("terminal", "3")).toBe("extension:two");
	});

	it("refuses DOM conflicts and audits orphans, missing and duplicates", () => {
		const Ledger = new ObjectOwnershipRegistry();

		Ledger.Register("scm-provider", "0", "stock:renderer", undefined);

		Ledger.Register("scm-provider", "1", "stock:renderer", undefined);

		expect(
			Ledger.AttachDom("scm-provider", "0", "stock:renderer", "scm0").Ok,
		).toBe(true);

		const Conflict = Ledger.AttachDom(
			"scm-provider",

			"1",

			"stock:renderer",

			"scm0",
		);

		expect(Conflict.Ok).toBe(false);

		if (!Conflict.Ok) expect(Conflict.Rejection.Kind).toBe("DomConflict");

		expect(
			Ledger.AttachDom("scm-provider", "1", "stock:renderer", "scm1").Ok,
		).toBe(true);

		const Audit = Ledger.AuditDom(["scm1", "scm1", "scm9"]);

		expect(Audit.Orphans).toEqual(["scm9"]);

		expect(Audit.Missing).toEqual(["scm0"]);

		expect(Audit.Duplicates).toEqual(["scm1"]);

		expect(Ledger.Counters().OrphansDetected).toBe(1);

		expect(Ledger.DetachDom("scm-provider", "1", "stock:renderer").Ok).toBe(
			true,
		);

		expect(Ledger.DomHandleOf("scm-provider", "1")).toBeUndefined();
	});

	it("clears while keeping sequence monotonic and orders entries by key", () => {
		const Ledger = new ObjectOwnershipRegistry();

		Ledger.Register("webview", "b", "extension:one", undefined);

		Ledger.Register("command", "a", "extension:two", undefined);

		expect(Ledger.Entries().map((Entry) => Entry.Key)).toEqual([
			"command:a",

			"webview:b",
		]);

		expect(Ledger.Clear()).toBe(2);

		expect(Ledger.IsEmpty()).toBe(true);

		const Next = Ledger.Register(
			"webview",

			"b",

			"extension:one",

			undefined,
		);

		expect(Next.Ok).toBe(true);

		if (Next.Ok) expect(Next.Value.Sequence).toBe(3);
	});
});
