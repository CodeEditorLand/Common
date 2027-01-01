/**
 * # Common/tests/SessionScope.test.ts: deterministic contract tests for the generation-fenced session scope.
 *
 * @module Common/tests/SessionScope.test
 *
 * ## Contract
 *
 * - `CreateSessionScope` set and map forms support insert/add/get/contains/remove/clear and ordered entries.
 * - `Clear` advances the generation even when empty; every `*AtGeneration` form refuses a stale fence with a canonical `Container<FencedOutcomeKind>` row whose `Body` is `{ Kind: "Stale", Supplied, Current }` without mutating, and a fence captured after the clear succeeds with `{ Kind: "Applied", Value }`.
 * - Every fenced outcome row validates through the canonical Container validator.
 * - Two consecutive restarts leave no stale handles, providers or terminal owners from either earlier session, and reattachment can register fresh entries.
 * - `MUST` fail on any violation; no silent skip.
 *
 * ## Limits
 *
 * - Pure in-memory cases only: no clock, filesystem or network.
 */

import { describe, expect, it } from "vitest";

import { ValidateContainer } from "../TypeScript/Function/Container.js";
import {
	CreateSessionScope,
	type FencedOutcome,
} from "../TypeScript/Function/SessionScope.js";

/** Project the typed body of one fenced outcome row and assert the row validates. */
const Outcome = <Value>(Row: FencedOutcome<Value>) => {
	expect(ValidateContainer(Row).Valid).toBe(true);

	return Row.Body;
};

describe("SessionScope", () => {
	it("set form adds, contains, removes and clears", () => {
		const Scope = CreateSessionScope<string>();

		expect(Scope.Generation()).toBe(0);

		expect(Scope.IsEmpty()).toBe(true);

		expect(Scope.Add("publisher.one")).toBe(true);

		expect(Scope.Add("publisher.one")).toBe(false);

		expect(Scope.Contains("publisher.one")).toBe(true);

		expect(Scope.Contains("publisher.two")).toBe(false);

		expect(Scope.Size()).toBe(1);

		expect(Scope.Remove("publisher.one")).toBe(true);

		expect(Scope.Remove("publisher.one")).toBeUndefined();

		expect(Scope.IsEmpty()).toBe(true);

		expect(Scope.Add("publisher.one")).toBe(true);

		expect(Scope.Clear()).toBe(1);

		expect(Scope.Generation()).toBe(1);

		expect(Scope.IsEmpty()).toBe(true);
	});

	it("map form inserts, gets, removes and preserves insertion order", () => {
		const Scope = CreateSessionScope<string, number>();

		expect(Scope.Insert("terminal.b", 2)).toBeUndefined();

		expect(Scope.Insert("terminal.a", 1)).toBeUndefined();

		expect(Scope.Insert("terminal.b", 9)).toBe(2);

		expect(Scope.Get("terminal.a")).toBe(1);

		expect(Scope.Get("terminal.b")).toBe(9);

		expect(Scope.Entries()).toEqual([
			["terminal.b", 9],

			["terminal.a", 1],
		]);

		expect(Scope.Remove("terminal.a")).toBe(1);

		expect(Scope.Remove("terminal.a")).toBeUndefined();

		expect(Scope.Size()).toBe(1);

		expect(Scope.Clear()).toBe(1);

		expect(Scope.IsEmpty()).toBe(true);

		expect(Scope.Generation()).toBe(1);
	});

	it("clear on an empty scope still advances the generation", () => {
		const Scope = CreateSessionScope<string>();

		expect(Scope.Clear()).toBe(0);

		expect(Scope.Generation()).toBe(1);

		expect(Scope.Clear()).toBe(0);

		expect(Scope.Generation()).toBe(2);
	});

	it("refuses stale generations without mutating", () => {
		const Scope = CreateSessionScope<string, number>();

		const First = Scope.Generation();

		expect(Outcome(Scope.InsertAtGeneration(First, "old", 1))).toEqual({
			Kind: "Applied",
			Value: undefined,
		});

		expect(Outcome(Scope.ClearAtGeneration(First))).toEqual({
			Kind: "Applied",
			Value: 1,
		});

		const Second = Scope.Generation();

		expect(Second).toBe(First + 1);

		const Stale = { Current: Second, Kind: "Stale", Supplied: First };

		expect(Outcome(Scope.InsertAtGeneration(First, "stale", 2))).toEqual(
			Stale,
		);

		expect(Outcome(Scope.GetAtGeneration(First, "old"))).toEqual(Stale);

		expect(Outcome(Scope.ContainsAtGeneration(First, "stale"))).toEqual(
			Stale,
		);

		expect(Outcome(Scope.RemoveAtGeneration(First, "stale"))).toEqual(
			Stale,
		);

		expect(Outcome(Scope.ClearAtGeneration(First))).toEqual(Stale);

		expect(Outcome(Scope.AddAtGeneration(First, "stale"))).toEqual(Stale);

		expect(Scope.Generation()).toBe(Second);

		expect(Scope.IsEmpty()).toBe(true);

		expect(Outcome(Scope.InsertAtGeneration(Second, "fresh", 3))).toEqual({
			Kind: "Applied",
			Value: undefined,
		});

		expect(Outcome(Scope.GetAtGeneration(Second, "fresh"))).toEqual({
			Kind: "Applied",
			Value: 3,
		});

		expect(Outcome(Scope.ContainsAtGeneration(Second, "fresh"))).toEqual({
			Kind: "Applied",
			Value: true,
		});

		expect(Outcome(Scope.RemoveAtGeneration(Second, "fresh"))).toEqual({
			Kind: "Applied",
			Value: 3,
		});

		expect(Outcome(Scope.ClearAtGeneration(Second))).toEqual({
			Kind: "Applied",
			Value: 0,
		});

		expect(Scope.Generation()).toBe(Second + 1);
	});

	it("two restarts leave no stale handles, providers or terminal owners", () => {
		const Terminals = CreateSessionScope<string, number>();

		const Providers = CreateSessionScope<number>();

		const Watched = CreateSessionScope<string>();

		const First = Terminals.Generation();

		expect(
			Outcome(Terminals.InsertAtGeneration(First, "ext-terminal-1", 10)),
		).toEqual({ Kind: "Applied", Value: undefined });

		expect(Outcome(Providers.AddAtGeneration(First, 1))).toEqual({
			Kind: "Applied",
			Value: true,
		});

		expect(
			Outcome(Watched.AddAtGeneration(First, "publisher.one")),
		).toEqual({
			Kind: "Applied",
			Value: true,
		});

		expect(Terminals.Clear()).toBe(1);

		expect(Providers.Clear()).toBe(1);

		expect(Watched.Clear()).toBe(1);

		expect(Terminals.Contains("ext-terminal-1")).toBe(false);

		expect(Providers.Contains(1)).toBe(false);

		expect(Watched.Contains("publisher.one")).toBe(false);

		const Second = Terminals.Generation();

		expect(
			Outcome(Terminals.InsertAtGeneration(Second, "ext-terminal-2", 20)),
		).toEqual({ Kind: "Applied", Value: undefined });

		expect(Outcome(Providers.AddAtGeneration(Second, 2))).toEqual({
			Kind: "Applied",
			Value: true,
		});

		expect(
			Outcome(Watched.AddAtGeneration(Second, "publisher.two")),
		).toEqual({
			Kind: "Applied",
			Value: true,
		});

		expect(Terminals.Clear()).toBe(1);

		expect(Providers.Clear()).toBe(1);

		expect(Watched.Clear()).toBe(1);

		const Third = Terminals.Generation();

		expect(
			Outcome(Terminals.InsertAtGeneration(First, "ext-terminal-1", 10))
				.Kind,
		).toBe("Stale");

		expect(
			Outcome(Terminals.InsertAtGeneration(Second, "ext-terminal-2", 20))
				.Kind,
		).toBe("Stale");

		expect(Outcome(Providers.AddAtGeneration(First, 1)).Kind).toBe("Stale");

		expect(Outcome(Providers.AddAtGeneration(Second, 2)).Kind).toBe(
			"Stale",
		);

		expect(
			Outcome(Watched.AddAtGeneration(First, "publisher.one")).Kind,
		).toBe("Stale");

		expect(
			Outcome(Watched.AddAtGeneration(Second, "publisher.two")).Kind,
		).toBe("Stale");

		expect(Terminals.IsEmpty()).toBe(true);

		expect(Providers.IsEmpty()).toBe(true);

		expect(Watched.IsEmpty()).toBe(true);

		expect(
			Outcome(Terminals.InsertAtGeneration(Third, "ext-terminal-3", 30)),
		).toEqual({ Kind: "Applied", Value: undefined });

		expect(Outcome(Providers.AddAtGeneration(Third, 3))).toEqual({
			Kind: "Applied",
			Value: true,
		});

		expect(
			Outcome(Watched.AddAtGeneration(Third, "publisher.three")),
		).toEqual({
			Kind: "Applied",
			Value: true,
		});

		expect(Terminals.Size()).toBe(1);

		expect(Providers.Entries()).toEqual([[3, true]]);

		expect(Watched.Size()).toBe(1);

		expect(Terminals.Contains("ext-terminal-1")).toBe(false);

		expect(Terminals.Contains("ext-terminal-2")).toBe(false);

		expect(Providers.Contains(1)).toBe(false);

		expect(Providers.Contains(2)).toBe(false);

		expect(Watched.Contains("publisher.one")).toBe(false);

		expect(Watched.Contains("publisher.two")).toBe(false);
	});
});
