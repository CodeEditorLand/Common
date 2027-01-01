/**
 * # Common/TypeScript/Function/SessionScope.ts: generation-fenced typed set/map for ext-host session state.
 *
 * @module Function/SessionScope
 *
 * ## Contract
 *
 * - `CreateSessionScope<Key, Value>()` returns one `SessionScope<Key, Value>`: a typed map, or a set when `Value` is the default `true`, carrying one monotonically increasing generation. It mirrors `Hosted::SessionScope<Key, Value>` in Rust so bridge, relay and renderer owners share one session-fencing primitive.
 * - `Insert(Key, Value) -> Value | undefined` replaces the entry and returns the previous value; `Add(Key) -> boolean` is the set form and reports whether the key was newly inserted. `Get(Key)`, `Contains(Key)`, `Remove(Key)`, `Size()`, `IsEmpty()` and `Entries()` read or mutate the current generation; `Entries()` returns `[Key, Value]` pairs in insertion order.
 * - `Clear() -> number` removes every entry and advances the generation, returning how many entries were removed; a clear on an empty scope still advances the generation so stale fences stay stale.
 * - `Generation() -> number` returns the current fence. Every operation also has a generation-fenced form (`InsertAtGeneration`, `AddAtGeneration`, `GetAtGeneration`, `ContainsAtGeneration`, `RemoveAtGeneration`, `ClearAtGeneration`) that returns the canonical `Container<FencedOutcomeKind<Value>>` row: `Body.Kind === "Stale"` with `Body.Supplied`/`Body.Current` when the supplied generation is not current and never mutates on a mismatch; a current fence returns `Body.Kind === "Applied"` with `Body.Value`.
 * - A scope is a plain in-memory `Map`; `Clear` is the only reset and no clock, timer or persistence is involved.
 *
 * ## Limits
 *
 * - In-memory only; never persisted across process restarts.
 * - Keys use `Map` identity semantics (`SameValueZero`), so object keys are matched by reference; callers use string, number or handle keys.
 * - The generation is a JavaScript `number`; it is exact for every realistic session count and wraps only past `Number.MAX_SAFE_INTEGER` clears, which is not modelled.
 * - Fencing rejects a stale generation supplied by the caller; it cannot stop a caller that never passes its generation from inserting into the current session. Owners capture `Generation()` at session start and pass it to the `*AtGeneration` forms for every session-scoped write.
 */

import type { Container, Kind, NoFacets } from "../Interface/Container.js";
import { CreateContainer } from "./Container.js";

/** Typed body of one generation-fenced operation outcome Container row. */
export type FencedOutcomeBody<Value> =
	| { readonly Kind: "Applied"; readonly Value: Value }
	| {
			readonly Kind: "Stale";

			readonly Supplied: number;

			readonly Current: number;
	  };

/** Kind schema of one generation-fenced operation outcome Container row. */
export interface FencedOutcomeKind<Value> extends Kind {
	readonly Body: FencedOutcomeBody<Value>;

	readonly Name: "FencedOutcome";

	readonly Facets: NoFacets;
}

/** Result of an operation whose generation no longer matches the scope, as a Container row. */
export type FencedOutcome<Value> = Container<FencedOutcomeKind<Value>>;

/** Builds one applied outcome row. */
const Applied = <Value>(Value: Value): FencedOutcome<Value> =>
	CreateContainer<FencedOutcomeKind<Value>>("FencedOutcome:Applied", {
		Kind: "Applied",
		Value,
	});

/** Builds one stale outcome row for a mismatched generation fence. */
const Stale = <Value>(
	Supplied: number,

	Current: number,
): FencedOutcome<Value> =>
	CreateContainer<FencedOutcomeKind<Value>>(
		`FencedOutcome:Stale:${Supplied}:${Current}`,

		{ Current, Kind: "Stale", Supplied },
	);

/** Generation-fenced typed map, or set when `Value` is the default `true`. */
export interface SessionScope<Key, Value = true> {
	/** Returns the current generation fence. */
	Generation(): number;

	/** Inserts or replaces `Key` and returns the previous value. */
	Insert(Key: Key, Value: Value): Value | undefined;

	/** Inserts or replaces `Key` only while `Generation` is current. */
	InsertAtGeneration(
		Generation: number,

		Key: Key,

		Value: Value,
	): FencedOutcome<Value | undefined>;

	/** Inserts `Key` as a set member; returns whether it was newly added. */
	Add(Key: Key): boolean;

	/** Inserts `Key` as a set member only while `Generation` is current. */
	AddAtGeneration(Generation: number, Key: Key): FencedOutcome<boolean>;

	/** Returns the value stored under `Key`, if any. */
	Get(Key: Key): Value | undefined;

	/** Returns the value stored under `Key` only while `Generation` is current. */
	GetAtGeneration(
		Generation: number,

		Key: Key,
	): FencedOutcome<Value | undefined>;

	/** Reports whether `Key` is present. */
	Contains(Key: Key): boolean;

	/** Reports whether `Key` is present only while `Generation` is current. */
	ContainsAtGeneration(Generation: number, Key: Key): FencedOutcome<boolean>;

	/** Removes `Key` and returns its previous value. */
	Remove(Key: Key): Value | undefined;

	/** Removes `Key` only while `Generation` is current. */
	RemoveAtGeneration(
		Generation: number,

		Key: Key,
	): FencedOutcome<Value | undefined>;

	/** Removes every entry and advances the generation; returns how many entries were removed. */
	Clear(): number;

	/** Clears the scope only while `Generation` is current. */
	ClearAtGeneration(Generation: number): FencedOutcome<number>;

	/** Returns the number of stored entries. */
	Size(): number;

	/** Reports whether the scope holds no entries. */
	IsEmpty(): boolean;

	/** Returns every entry in insertion order. */
	Entries(): Array<[Key, Value]>;
}

/** Creates one empty generation-fenced scope at generation `0`. */
export function CreateSessionScope<Key, Value = true>(): SessionScope<
	Key,
	Value
> {
	let Entries = new Map<Key, Value>();

	let CurrentGeneration = 0;

	const Check = <Result>(
		Generation: number,
	): FencedOutcome<Result> | undefined =>
		Generation === CurrentGeneration
			? undefined
			: Stale<Result>(Generation, CurrentGeneration);

	return {
		Generation: () => CurrentGeneration,

		Insert(Key: Key, Value: Value): Value | undefined {
			const Previous = Entries.get(Key);

			Entries.set(Key, Value);

			return Previous;
		},

		InsertAtGeneration(
			Generation: number,

			Key: Key,

			Value: Value,
		): FencedOutcome<Value | undefined> {
			const StaleOutcome = Check<Value | undefined>(Generation);

			if (StaleOutcome) return StaleOutcome;

			const Previous = Entries.get(Key);

			Entries.set(Key, Value);

			return Applied<Value | undefined>(Previous);
		},

		Add(Key: Key): boolean {
			const New = !Entries.has(Key);

			Entries.set(Key, true as Value);

			return New;
		},

		AddAtGeneration(Generation: number, Key: Key): FencedOutcome<boolean> {
			const StaleOutcome = Check<boolean>(Generation);

			if (StaleOutcome) return StaleOutcome;

			const New = !Entries.has(Key);

			Entries.set(Key, true as Value);

			return Applied<boolean>(New);
		},

		Get: (Key: Key): Value | undefined => Entries.get(Key),

		GetAtGeneration(
			Generation: number,

			Key: Key,
		): FencedOutcome<Value | undefined> {
			const StaleOutcome = Check<Value | undefined>(Generation);

			if (StaleOutcome) return StaleOutcome;

			return Applied<Value | undefined>(Entries.get(Key));
		},

		Contains: (Key: Key): boolean => Entries.has(Key),

		ContainsAtGeneration(
			Generation: number,

			Key: Key,
		): FencedOutcome<boolean> {
			const StaleOutcome = Check<boolean>(Generation);

			if (StaleOutcome) return StaleOutcome;

			return Applied<boolean>(Entries.has(Key));
		},

		Remove(Key: Key): Value | undefined {
			const Previous = Entries.get(Key);

			Entries.delete(Key);

			return Previous;
		},

		RemoveAtGeneration(
			Generation: number,

			Key: Key,
		): FencedOutcome<Value | undefined> {
			const StaleOutcome = Check<Value | undefined>(Generation);

			if (StaleOutcome) return StaleOutcome;

			const Previous = Entries.get(Key);

			Entries.delete(Key);

			return Applied<Value | undefined>(Previous);
		},

		Clear(): number {
			const Removed = Entries.size;

			Entries = new Map<Key, Value>();

			CurrentGeneration += 1;

			return Removed;
		},

		ClearAtGeneration(Generation: number): FencedOutcome<number> {
			const StaleOutcome = Check<number>(Generation);

			if (StaleOutcome) return StaleOutcome;

			const Removed = Entries.size;

			Entries = new Map<Key, Value>();

			CurrentGeneration += 1;

			return Applied<number>(Removed);
		},

		Size: (): number => Entries.size,

		IsEmpty: (): boolean => Entries.size === 0,

		Entries: (): Array<[Key, Value]> => Array.from(Entries.entries()),
	};
}
