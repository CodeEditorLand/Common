/**
 * # Common/tests/ObjectOwnershipRegistry.test.ts: per-object ownership DOM helper and TypeScript ledger tests.
 *
 * @module Common/tests/ObjectOwnershipRegistry
 *
 * ## Contract
 *
 * - Key and DOM helpers round-trip and numeric handles reject non-decimal ids.
 * - `ObjectOwnershipRegistry` enforces one owner per object: exclusive
 *   `Register` refuses duplicates and counts them, `Upsert` replaces only the
 *   same owner, `Update`/`Dispose` require the owner, `DisposeOwner` removes
 *   only that owner's objects.
 * - `AttachDom` refuses a DOM handle already owned by another object and
 *   `AuditDom` reports orphans, missing handles and duplicate observed
 *   handles; the generated `AuditObjectOwnershipDomHandles` scopes the same
 *   audit to one family prefix.
 * - Receipts carry `Created` (true on first registration, false on same-owner
 *   update/upsert) and a monotonic `Sequence`; `Release` removes an object
 *   without an owner check (state teardown) and clears its DOM association.
 * - The ledger key mirrors `Hosted::Object::Key::Is_Valid`: a lowercase kebab
 *   family slug plus a non-empty printable opaque id (no whitespace, control
 *   characters or path separators), so a hex-encoded provider key is a valid
 *   object id for a `NumericHandle` family while the generated
 *   `ObjectOwnershipIDValid` keeps enforcing per-family id shapes for DOM ids.
 *
 * ## Limits
 *
 * - Pure in-memory contract and ledger only; does not start Mountain, Tauri or
 *   a webview and does not read the DOM.
 */

import { describe, expect, it } from "vitest";

import { ValidateContainer } from "../TypeScript/Function/Container.js";
import { ObjectOwnershipRegistry } from "../TypeScript/Function/ObjectOwnershipRegistry.js";
import {
	AuditObjectOwnershipDomHandles,
	ObjectOwnershipDomID,
	ObjectOwnershipIDValid,
	ObjectOwnershipKey,
	ParseObjectOwnershipDomID,
	ValidateObjectOwnershipDomID,
} from "../TypeScript/Generated/ObjectOwnership.js";

describe("ObjectOwnership contract", () => {
	it("round-trips DOM handles and enforces numeric handle shape", () => {
		expect(ObjectOwnershipDomID("scm-provider", "0")).toBe("scm0");

		expect(ParseObjectOwnershipDomID("scm-provider", "scm0")).toBe("0");

		expect(
			ParseObjectOwnershipDomID("scm-provider", "status.foo"),
		).toBeUndefined();

		expect(ObjectOwnershipDomID("scm-provider", "abc")).toBeUndefined();

		expect(
			ValidateObjectOwnershipDomID("terminal", "12", "terminal-12"),
		).toBe(true);

		expect(
			ValidateObjectOwnershipDomID("terminal", "12", "terminal-13"),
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

		expect(
			Ledger.Register(
				"status-item",

				"entry-1",

				"extension:one",

				undefined,
			).Ok,
		).toBe(true);

		const Second = Ledger.Register(
			"status-item",

			"entry-1",

			"extension:two",

			undefined,
		);

		expect(Second.Ok).toBe(false);

		if (!Second.Ok) {
			expect(Second.Rejection.Body.Kind).toBe("Duplicate");

			expect(Second.Rejection.Body.Code).toBe(
				"common.provider.registration",
			);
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

		expect(
			Ledger.Upsert(
				"command",

				"workbench.action.save",

				"extension:one",

				"second",
			).Ok,
		).toBe(true);

		expect(Ledger.Get("command", "workbench.action.save")?.Body.Value).toBe(
			"second",
		);

		expect(
			Ledger.Upsert(
				"command",

				"workbench.action.save",

				"extension:two",

				"third",
			).Ok,
		).toBe(false);

		expect(
			Ledger.Update(
				"command",

				"workbench.action.save",

				"extension:two",

				"fourth",
			).Ok,
		).toBe(false);

		expect(
			Ledger.Dispose(
				"command",

				"workbench.action.save",

				"extension:two",
			).Ok,
		).toBe(false);

		expect(Ledger.Len()).toBe(1);

		expect(
			Ledger.Dispose(
				"command",

				"workbench.action.save",

				"extension:one",
			).Ok,
		).toBe(true);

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

		if (!Conflict.Ok)
			expect(Conflict.Rejection.Body.Kind).toBe("DomConflict");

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

		expect(Ledger.Entries().map((Entry) => Entry.Body.Key)).toEqual([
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

		if (Next.Ok) expect(Next.Value.Body.Sequence).toBe(3);
	});

	it("reports Created and a monotonic Sequence on receipts", () => {
		const Ledger = new ObjectOwnershipRegistry<string>();

		const First = Ledger.Register("command", "save", "extension:one", "v1");

		expect(First.Ok).toBe(true);

		if (First.Ok) {
			expect(First.Value.Body.Created).toBe(true);

			expect(First.Value.Body.Sequence).toBe(1);

			expect(ValidateContainer(First.Value).Valid).toBe(true);

			expect(
				ValidateContainer(Ledger.Get("command", "save")!).Valid,
			).toBe(true);
		}

		const Upserted = Ledger.Upsert(
			"command",

			"save",

			"extension:one",

			"v2",
		);

		expect(Upserted.Ok).toBe(true);

		if (Upserted.Ok) {
			expect(Upserted.Value.Body.Created).toBe(false);

			expect(Upserted.Value.Body.Sequence).toBe(1);
		}

		const Updated = Ledger.Update("command", "save", "extension:one", "v3");

		expect(Updated.Ok).toBe(true);

		if (Updated.Ok) {
			expect(Updated.Value.Body.Created).toBe(false);

			expect(Updated.Value.Body.Sequence).toBe(1);
		}

		const Second = Ledger.Upsert("command", "open", "extension:one", "v1");

		expect(Second.Ok).toBe(true);

		if (Second.Ok) {
			expect(Second.Value.Body.Created).toBe(true);

			expect(Second.Value.Body.Sequence).toBe(2);
		}

		expect(Ledger.Sequence()).toBe(2);

		expect(Ledger.Counters().Registrations).toBe(2);

		expect(Ledger.Counters().Updates).toBe(2);
	});

	it("releases an object without an owner check and clears its DOM handle", () => {
		const Ledger = new ObjectOwnershipRegistry();

		Ledger.Register("scm-provider", "0", "stock:renderer", undefined);

		Ledger.AttachDom("scm-provider", "0", "stock:renderer", "scm0");

		expect(Ledger.Release("scm-provider", "0")?.Body.Owner).toBe(
			"stock:renderer",
		);

		expect(Ledger.IsEmpty()).toBe(true);

		expect(Ledger.DomHandleOf("scm-provider", "0")).toBeUndefined();

		expect(Ledger.Counters().Disposals).toBe(1);

		expect(Ledger.Release("scm-provider", "0")).toBeUndefined();

		const Audit = Ledger.AuditDom(["scm0"]);

		expect(Audit.Orphans).toEqual(["scm0"]);
	});

	it("validates the ledger key like Hosted::Object::Key and keeps the generated id shape separate", () => {
		const Ledger = new ObjectOwnershipRegistry<number>();

		// Hex-encoded provider keys are opaque ids: valid for NumericHandle
		// families in the ledger even though the DOM contract id shape is numeric.
		expect(
			Ledger.Register(
				"language-provider",

				"6964656e7469666965723a68616e646c653a37",

				"Sky/Bridge",

				1,
			).Ok,
		).toBe(true);

		expect(ObjectOwnershipIDValid("language-provider", "abc")).toBe(false);

		const BadId = Ledger.Register("command", "has space", "owner", 1);

		expect(BadId.Ok).toBe(false);

		if (!BadId.Ok) {
			expect(BadId.Rejection.Body.Kind).toBe("InvalidKey");

			expect(BadId.Rejection.Body.Code).toBe("common.argument.invalid");
		}

		for (const Bad of ["with/slash", "with\\slash", "", "line\nbreak"]) {
			expect(Ledger.Register("command", Bad, "owner", 1).Ok).toBe(false);
		}

		expect(Ledger.Register("Bad Family", "id", "owner", 1).Ok).toBe(false);

		expect(Ledger.Register("-leading", "id", "owner", 1).Ok).toBe(false);

		const BadOwner = Ledger.Register("command", "id", "   ", 1);

		expect(BadOwner.Ok).toBe(false);

		if (!BadOwner.Ok)
			expect(BadOwner.Rejection.Body.Kind).toBe("InvalidOwner");
	});
});
