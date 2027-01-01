/**
 * # Common/tests/ProviderRegistration.test.ts: typed provider-registration broker tests.
 *
 * @module Common/tests/ProviderRegistration
 *
 * ## Contract
 *
 * - The generated table carries every provider family once with a canonical
 *   name and key kind.
 * - `Register` refuses an existing key with the typed `duplicate` diagnostic.
 * - `Replace` updates a key owned by the same owner and refuses another owner.
 * - `Unregister` is owner-checked; `Release` is the state-teardown removal.
 * - Key kind and unknown-family mistakes return typed `key-kind`/`invalid`
 *   diagnostics.
 * - The broker delegates every write to the one `ObjectOwnershipRegistry`
 *   ledger (hex-encoded provider key as the opaque object ID, write generation
 *   as the payload), mirroring Rust `Hosted::Registration::Broker`: an injected
 *   ledger sees every registration, update and release with no second map,
 *   `Replace` reports `Created`, `Unregister` maps unknown/not-owner refusals,
 *   and `identifier:` keys register for `NumericHandle` families (the ledger ID
 *   is opaque hex).
 *
 * ## Limits
 *
 * - Pure in-memory cases only: no clock, filesystem or network.
 */

import { describe, expect, it } from "vitest";

import { ObjectOwnershipRegistry } from "../TypeScript/Function/ObjectOwnershipRegistry.js";
import {
	GlobalProviderRegistrationBroker,
	ProviderRegistrationBroker,
	ProviderRegistrationRowOf,
	ProviderRegistrationRows,
} from "../TypeScript/Generated/ProviderRegistration/ProviderRegistration.js";

describe("ProviderRegistration", () => {
	it("carries every provider family once", () => {
		const Names = ProviderRegistrationRows.map((Row) => Row.Family);

		expect(new Set(Names).size).toBe(Names.length);

		expect(Names).toContain("language-provider");

		expect(Names).toContain("diagnostic");

		expect(Names).toContain("decoration");

		expect(Names).toContain("scm-provider");

		expect(Names).toContain("test");

		expect(Names).toContain("debug");

		expect(Names).toContain("webview");

		expect(Names).toContain("terminal");

		expect(Names).toContain("task");

		expect(Names).toContain("comment");

		expect(Names).toContain("notebook");

		expect(Names).toContain("chat");

		expect(Names).not.toContain("quickDiff");

		expect(ProviderRegistrationRowOf("language-provider")?.KeyKind).toBe(
			"identifier",
		);

		expect(ProviderRegistrationRowOf("webview")?.KeyKind).toBe(
			"identifier",
		);

		for (const Row of ProviderRegistrationRows) {
			expect(ProviderRegistrationRowOf(Row.Family)).toEqual(Row);
		}

		expect(ProviderRegistrationRowOf("missing")).toBeUndefined();
	});

	it("refuses a duplicate registration with a typed diagnostic", () => {
		const Broker = new ProviderRegistrationBroker();

		expect(
			Broker.RegisterLanguageFeature("handle:7", "cocoon-main").Ok,
		).toBe(true);

		const Refused = Broker.RegisterLanguageFeature(
			"handle:7",

			"cocoon-main",
		);

		expect(Refused.Ok).toBe(false);

		if (!Refused.Ok) {
			expect(Refused.Refusal.Kind).toBe("duplicate");

			expect(Refused.Refusal.Code).toBe(
				"provider.registration.duplicate",
			);

			expect(Refused.Refusal.ExistingOwner).toBe("cocoon-main");

			expect(Refused.Refusal.AttemptedOwner).toBe("cocoon-main");
		}
	});

	it("replaces only for the same owner", () => {
		const Broker = new ProviderRegistrationBroker();

		expect(Broker.ReplaceWebview("view:tree", "cocoon-main").Ok).toBe(true);

		const Updated = Broker.ReplaceWebview("view:tree", "cocoon-main");

		expect(Updated.Ok).toBe(true);

		if (Updated.Ok) expect(Updated.Outcome.Created).toBe(false);

		const Refused = Broker.ReplaceWebview("view:tree", "cocoon-other");

		expect(Refused.Ok).toBe(false);

		if (!Refused.Ok) expect(Refused.Refusal.Kind).toBe("duplicate");

		expect(Broker.Owner("webview", "identifier:view:tree")).toBe(
			"cocoon-main",
		);
	});

	it("checks the owner on unregister and releases without one", () => {
		const Broker = new ProviderRegistrationBroker();

		expect(Broker.RegisterDebug("configuration:4", "cocoon-main").Ok).toBe(
			true,
		);

		const Refused = Broker.UnregisterDebug(
			"configuration:4",

			"cocoon-other",
		);

		expect(Refused.Ok).toBe(false);

		if (!Refused.Ok) {
			expect(Refused.Refusal.Kind).toBe("not-owner");

			expect(Refused.Refusal.Code).toBe(
				"provider.registration.not-owner",
			);
		}

		expect(Broker.ReleaseDebug("configuration:4")?.Owner).toBe(
			"cocoon-main",
		);

		expect(Broker.ReleaseDebug("configuration:4")).toBeUndefined();
	});

	it("refuses a wrong key kind and an unknown family", () => {
		const Broker = new ProviderRegistrationBroker();

		const WrongKind = Broker.Register("webview", "handle:3", "owner");

		expect(WrongKind.Ok).toBe(false);

		if (!WrongKind.Ok) {
			expect(WrongKind.Refusal.Kind).toBe("key-kind");

			expect(WrongKind.Refusal.Code).toBe(
				"provider.registration.key-kind",
			);
		}

		const Unknown = Broker.Register("missing", "identifier:x", "owner");

		expect(Unknown.Ok).toBe(false);

		if (!Unknown.Ok) expect(Unknown.Refusal.Kind).toBe("invalid");
	});

	it("keeps one process-global broker for the installers", () => {
		GlobalProviderRegistrationBroker.Clear();

		expect(
			GlobalProviderRegistrationBroker.RegisterWebview(
				"view:global",

				"Sky/Bridge",
			).Ok,
		).toBe(true);

		expect(
			GlobalProviderRegistrationBroker.Contains(
				"webview",

				"identifier:view:global",
			),
		).toBe(true);

		expect(GlobalProviderRegistrationBroker.Clear()).toBe(1);
	});

	it("writes through one injected ObjectOwnershipRegistry ledger with no second map", () => {
		const Ledger = new ObjectOwnershipRegistry<number>();

		const Broker = new ProviderRegistrationBroker(Ledger);

		expect(Broker.RegisterWebview("view:tree", "Sky/Bridge").Ok).toBe(true);

		expect(Ledger.Len()).toBe(1);

		const Stored = Ledger.Entries()[0];

		expect(Stored?.Body.Family).toBe("webview");

		expect(Stored?.Body.Owner).toBe("Sky/Bridge");

		expect(Stored?.Body.Value).toBe(1);

		expect(Stored?.Body.ID).toMatch(/^[0-9a-f]+$/);

		const Updated = Broker.ReplaceWebview("view:tree", "Sky/Bridge");

		expect(Updated.Ok).toBe(true);

		if (Updated.Ok) expect(Updated.Outcome.Created).toBe(false);

		expect(Ledger.Counters().Registrations).toBe(1);

		expect(Ledger.Counters().Updates).toBe(1);

		expect(Broker.ReleaseWebview("view:tree")?.Owner).toBe("Sky/Bridge");

		expect(Ledger.Counters().Disposals).toBe(1);

		expect(Ledger.IsEmpty()).toBe(true);

		expect(Broker.Clear()).toBe(0);
	});

	it("registers identifier keys for NumericHandle families through the opaque hex ledger id", () => {
		const Ledger = new ObjectOwnershipRegistry<number>();

		const Broker = new ProviderRegistrationBroker(Ledger);

		expect(
			Broker.RegisterLanguageFeature(
				"registry:completionProvider",

				"Sky/Bridge",
			).Ok,
		).toBe(true);

		expect(
			Broker.Owner(
				"language-provider",

				"identifier:registry:completionProvider",
			),
		).toBe("Sky/Bridge");

		expect(
			Broker.EntriesOf("language-provider").map((Entry) => Entry.Key),
		).toEqual(["identifier:registry:completionProvider"]);

		// The raw generated ObjectOwnership id shape still rejects a non-numeric
		// language-provider DOM id; the ledger id is opaque hex.
		expect(
			Ledger.Get("language-provider", "registry:completionProvider"),
		).toBeUndefined();

		expect(Broker.RegisterTask(7, "cocoon-main").Ok).toBe(true);

		expect(Broker.Owner("task", "handle:7")).toBe("cocoon-main");
	});

	it("maps ledger refusals and preserves generation across refused writes", () => {
		const Broker = new ProviderRegistrationBroker();

		expect(Broker.CurrentGeneration()).toBe(0);

		expect(Broker.RegisterDiagnostic("owner:1", "cocoon-main").Ok).toBe(
			true,
		);

		expect(Broker.CurrentGeneration()).toBe(1);

		const Duplicate = Broker.RegisterDiagnostic("owner:1", "cocoon-main");

		expect(Duplicate.Ok).toBe(false);

		if (!Duplicate.Ok) {
			expect(Duplicate.Refusal.Kind).toBe("duplicate");

			expect(Duplicate.Refusal.ExistingOwner).toBe("cocoon-main");

			expect(Duplicate.Refusal.AttemptedOwner).toBe("cocoon-main");

			expect(Duplicate.Refusal.Message).toContain(
				"is already owned by 'cocoon-main'",
			);
		}

		const Replaced = Broker.ReplaceDiagnostic("owner:1", "cocoon-main");

		expect(Replaced.Ok).toBe(true);

		if (Replaced.Ok) expect(Replaced.Outcome.Created).toBe(false);

		expect(Broker.CurrentGeneration()).toBe(2);

		const Unknown = Broker.UnregisterDiagnostic("owner:2", "cocoon-main");

		expect(Unknown.Ok).toBe(false);

		if (!Unknown.Ok) {
			expect(Unknown.Refusal.Kind).toBe("unknown");

			expect(Unknown.Refusal.Code).toBe("provider.registration.unknown");
		}

		const NotOwner = Broker.UnregisterDiagnostic("owner:1", "cocoon-other");

		expect(NotOwner.Ok).toBe(false);

		if (!NotOwner.Ok) {
			expect(NotOwner.Refusal.Kind).toBe("not-owner");

			expect(NotOwner.Refusal.Code).toBe(
				"provider.registration.not-owner",
			);

			expect(NotOwner.Refusal.ExistingOwner).toBe("cocoon-main");

			expect(NotOwner.Refusal.AttemptedOwner).toBe("cocoon-other");
		}

		// Refused writes do not advance the broker generation.
		expect(Broker.CurrentGeneration()).toBe(2);

		expect(Broker.UnregisterDiagnostic("owner:1", "cocoon-main").Ok).toBe(
			true,
		);

		expect(Broker.CurrentGeneration()).toBe(3);

		expect(Broker.ReleaseFamily("diagnostic")).toEqual([]);

		const EmptyOwner = Broker.RegisterDebug("configuration:1", "   ");

		expect(EmptyOwner.Ok).toBe(false);

		if (!EmptyOwner.Ok) {
			expect(EmptyOwner.Refusal.Kind).toBe("invalid");

			expect(EmptyOwner.Refusal.Message).toContain(
				"owner must not be empty",
			);
		}

		const EmptyKey = Broker.RegisterDebug(
			"configuration:   ",

			"cocoon-main",
		);

		expect(EmptyKey.Ok).toBe(false);

		if (!EmptyKey.Ok) expect(EmptyKey.Refusal.Kind).toBe("invalid");
	});

	it("orders family entries by provider key and releases a family", () => {
		const Broker = new ProviderRegistrationBroker();

		Broker.ReplaceWebview("view:b", "Sky/Bridge");

		Broker.ReplaceWebview("serializer:a", "Sky/Bridge");

		Broker.ReplaceWebview("view:a", "Sky/Bridge");

		expect(Broker.EntriesOf("webview").map((Entry) => Entry.Key)).toEqual([
			"identifier:serializer:a",

			"identifier:view:a",

			"identifier:view:b",
		]);

		const Released = Broker.ReleaseFamily("webview");

		expect(Released.length).toBe(3);

		expect(Broker.IsEmpty()).toBe(true);

		expect(Broker.EntriesOf("webview")).toEqual([]);
	});
});
