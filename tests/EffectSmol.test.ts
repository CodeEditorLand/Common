/**
 * # Common/tests/EffectSmol.test.ts: runtime contract tests for `Async`, container, `Ref`, `PubSub`, and `Result`.
 *
 * @module Common/tests/EffectSmol.test
 *
 * ## Contract
 *
 * - `Async` MUST round-trip `succeed`/`fail`, convert a thrown error from `from` to `UnhandledError`, and reject a thrown error from `try` as `ok: false`; `map` transforms ok values while passing errors through.
 * - `CreateServiceToken` MUST return the same symbol for the same name and distinct symbols for different names; `get` MUST memoise and throw on unknown tokens; `freeze` MUST prevent registration; `registerAll` MUST wire multiple tokens; `CreateMockServiceLayer` MUST register a mock factory.
 * - `createRef` MUST return the initial value, apply `set`/`update`, and notify subscribers on `set` until unsubscribed.
 * - `createPubSub` MUST fan out to all subscribers, stop after unsubscribe, and track `subscriberCount`.
 * - `Ok`/`Err` MUST produce `AsyncOk`/`AsyncErr` shapes that `isOk`/`isErr` narrow.
 * - `MUST` run under `vitest`, importing from `Configuration/Source/<Module>/...`.
 *
 * ## Limits
 *
 * - Covers five modules, not only `EffectSmol`; `Async.timeout`, `abortable`, `flatMap`, `catch`, `Ref.changes`, and `Result.unwrap`/`unwrapErr` are not exercised.
 * - Does not assert error messages or thrown types; it only checks shapes and truthiness.
 * - Declares a local `ServiceToken<T>` type at the bottom to keep a type reference alive; the file is not a single-subject test module.
 */

import { describe, expect, it } from "vitest";

import CreateServiceContainer from "../Configuration/Source/ServiceContainer/Function/CreateContainer.js";

import CreateServiceLayer from "../Configuration/Source/ServiceContainer/Function/CreateLayer.js";

import CreateMockServiceLayer from "../Configuration/Source/ServiceContainer/Function/CreateMockLayer.js";

import CreateServiceToken from "../Configuration/Source/ServiceContainer/Function/CreateToken.js";

import Async from "../Configuration/Source/EffectSmol/Value/Async.js";

import createPubSub from "../Configuration/Source/PubSub/Function/CreatePubSub.js";

import createRef from "../Configuration/Source/Ref/Function/CreateRef.js";

import Err from "../Configuration/Source/Result/Function/Err.js";

import isErr from "../Configuration/Source/Result/Function/IsErr.js";

import isOk from "../Configuration/Source/Result/Function/IsOk.js";

import Ok from "../Configuration/Source/Result/Function/Ok.js";

// ──────────────────────────────────────────────
// Async (replaces Effect<T, E>)
// ──────────────────────────────────────────────

describe("Async", () => {
	it("succeed / fail round-trip", async () => {
		expect(await Promise.resolve(Async.succeed(42))).toEqual({
			ok: true,
			value: 42,
		});

		expect(
			await Promise.resolve(Async.fail("NotFound", { id: "x" })),
		).toEqual({
			error: { cause: { id: "x" }, type: "NotFound" },
			ok: false,
		});
	});

	it("Async.from catches thrown errors", async () => {
		const r = await Async.from(async () => {
			throw new Error("boom");
		});

		expect(r.ok).toBe(false);

		if (!r.ok) expect(r.error.type).toBe("UnhandledError");
	});

	it("Async.try catches sync throw", async () => {
		expect(
			(
				await Async.try(() => {
					throw new Error("sync");
				})
			).ok,
		).toBe(false);
	});

	it("Async.from resolves normally", async () => {
		expect(await Async.from(async () => "hello")).toEqual({
			ok: true,
			value: "hello",
		});
	});

	it("Async.map transforms ok value", async () => {
		const base = Promise.resolve(Async.succeed(10));

		expect(await Async.map(base, (v) => v * 2)).toEqual({
			ok: true,
			value: 20,
		});
	});

	it("Async.map passes err unchanged", async () => {
		const base = Promise.resolve(Async.fail<"E">("E"));

		expect((await Async.map(base, (v: number) => v * 2)).ok).toBe(false);
	});
});

// ──────────────────────────────────────────────
// Container
// ──────────────────────────────────────────────

describe("Container", () => {
	it("token identity - same name produces same symbol", () => {
		const A = CreateServiceToken<number>("SameService");

		const B = CreateServiceToken<number>("SameService");

		expect(A).toBe(B);
	});

	it("token uniqueness - different names are distinct", () => {
		const A = CreateServiceToken<number>("ServiceA");

		const B = CreateServiceToken<number>("ServiceB");

		expect(A).not.toBe(B);
	});

	it("register + get synchronous service", () => {
		const Token = CreateServiceToken<{ value: number }>("SyncSvc");

		const container = CreateServiceContainer();

		container.register(Token, () => ({ value: 42 }));

		expect(container.get(Token)).toEqual({ value: 42 });
	});

	it("get is memoised (same instance)", () => {
		const Token = CreateServiceToken<object>("MemoSvc");

		const container = CreateServiceContainer();

		container.register(Token, () => ({}));

		expect(container.get(Token)).toBe(container.get(Token));
	});

	it("get throws on unknown token", () => {
		const Token = CreateServiceToken<unknown>("UnknownSvc");

		const container = CreateServiceContainer();

		expect(() => container.get(Token)).toThrow();
	});

	it("registerAll wires multiple tokens", () => {
		const NumToken = CreateServiceToken<number>("Num");

		const StrToken = CreateServiceToken<string>("Str");

		const container = CreateServiceContainer();

		container.registerAll([
			[NumToken, () => 1],

			[StrToken, () => "hello"],
		]);

		expect(container.get(NumToken)).toBe(1);

		expect(container.get(StrToken)).toBe("hello");
	});

	it("freeze prevents further registration", () => {
		const Token = CreateServiceToken<number>("FrozenSvc");

		const container = CreateServiceContainer().freeze();

		expect(() => container.register(Token, () => 1)).toThrow();
	});

	it("CreateMockServiceLayer overrides via container", () => {
		const Token = CreateServiceToken<number>("MockSvc");

		const mock = CreateMockServiceLayer(Token, 99);

		const container = CreateServiceContainer();

		container.register(mock.Body.token, mock.Body.factory, {
			deps: mock.Body.deps as ServiceToken<unknown>[],
		});

		expect(container.get(Token)).toBe(99);
	});
});

// ──────────────────────────────────────────────
// Ref
// ──────────────────────────────────────────────

describe("createRef", () => {
	it("get returns initial value", () => {
		expect(createRef(0).get()).toBe(0);
	});

	it("set updates value", () => {
		const ref = createRef(0);

		ref.set(5);

		expect(ref.get()).toBe(5);
	});

	it("update applies transform", () => {
		const ref = createRef(2);

		ref.update((v) => v * 3);

		expect(ref.get()).toBe(6);
	});

	it("subscribe notifies on set", () => {
		const ref = createRef(0);

		const values: number[] = [];

		const unsub = ref.subscribe((v) => values.push(v));

		ref.set(1);

		ref.set(2);

		unsub();

		ref.set(3);

		expect(values).toEqual([1, 2]);
	});
});

// ──────────────────────────────────────────────
// PubSub
// ──────────────────────────────────────────────

describe("createPubSub", () => {
	it("fan-out delivers to all subscribers", () => {
		const bus = createPubSub<number>();

		const a: number[] = [];

		const b: number[] = [];

		bus.subscribe((v) => a.push(v));

		bus.subscribe((v) => b.push(v));

		bus.publish(1);

		bus.publish(2);

		expect(a).toEqual([1, 2]);

		expect(b).toEqual([1, 2]);
	});

	it("unsubscribed listener stops receiving", () => {
		const bus = createPubSub<number>();

		const received: number[] = [];

		const unsub = bus.subscribe((v) => received.push(v));

		bus.publish(1);

		unsub();

		bus.publish(2);

		expect(received).toEqual([1]);
	});

	it("subscriberCount tracks live subscriptions", () => {
		const bus = createPubSub<void>();

		expect(bus.subscriberCount).toBe(0);

		const unsub = bus.subscribe(() => {});

		expect(bus.subscriberCount).toBe(1);

		unsub();

		expect(bus.subscriberCount).toBe(0);
	});
});

// ──────────────────────────────────────────────
// Result helpers
// ──────────────────────────────────────────────

describe("Result", () => {
	it("Ok produces AsyncOk shape", () => {
		const r = Ok(42);

		expect(r).toEqual({ ok: true, value: 42 });

		expect(isOk(r)).toBe(true);
	});

	it("Err produces AsyncErr shape", () => {
		const r = Err("NotFound", { id: "x" });

		expect(r.ok).toBe(false);

		expect(isErr(r)).toBe(true);

		if (!r.ok) expect(r.error.type).toBe("NotFound");
	});
});

// TypeScript import only - keep type reference alive
type ServiceToken<T> = ReturnType<typeof CreateServiceToken<T>>;