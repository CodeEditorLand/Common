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
 *
 * ## Limits
 *
 * - Pure in-memory cases only: no clock, filesystem or network.
 */

import { describe, expect, it } from "vitest";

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
});
