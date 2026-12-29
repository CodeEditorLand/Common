/**
 * # Common/tests/Container.test.ts: registration, resolution, and failure rules for the container.
 *
 * @module Common/tests/Container.test
 *
 * ## Contract
 *
 * - Identical re-registration MUST be idempotent; a different factory MUST throw `/already/`.
 * - `get` MUST throw `/cycle/` on a resolution cycle, `/unregistered dependency/` for a missing declared dependency, and `/thenable/` for a thenable factory result.
 * - `freeze()` MUST refuse later registration (`/frozen/`) while resolution keeps working.
 * - `has()` MUST report registration without calling the factory.
 * - `createMutableContainer` MUST override lazily, resolve an override's declared dependency from the base, and fall through to the base for unoverridden tokens.
 *
 * ## Limits
 *
 * - Matches error messages by regex, not error types; message wording changes break these tests.
 * - Does not test `createLayer`, `createMockLayer`, `registerAll`, frozen mutable containers, or `register` conflicts on the mutable container.
 */

import { describe, expect, it } from "vitest";

import createContainer from "../Configuration/Source/Container/Function/CreateContainer.js";

import createMutableContainer from "../Configuration/Source/Container/Function/CreateMutableContainer.js";

import createToken from "../Configuration/Source/Container/Function/CreateToken.js";

describe("Container", () => {
	it("treats an identical re-registration as idempotent", () => {
		const Token = createToken<number>("Idempotent");

		const container = createContainer();

		const factory = () => 1;

		container.register(Token, factory);

		expect(() => container.register(Token, factory)).not.toThrow();

		expect(container.get(Token)).toBe(1);
	});

	it("refuses a conflicting registration", () => {
		const Token = createToken<number>("Conflict");

		const container = createContainer();

		container.register(Token, () => 1);

		expect(() => container.register(Token, () => 2)).toThrow(/already/);
	});

	it("names a resolution cycle", () => {
		const A = createToken<number>("CycleA");

		const B = createToken<number>("CycleB");

		const container = createContainer();

		container.register(A, () => container.get(B) + 1);

		container.register(B, () => container.get(A) + 1);

		expect(() => container.get(A)).toThrow(/cycle/);
	});

	it("refuses a declared dependency that is not registered", () => {
		const Missing = createToken<number>("MissingDep");

		const Dependent = createToken<number>("Dependent");

		const container = createContainer();

		container.register(Dependent, () => 1, { deps: [Missing] });

		expect(() => container.get(Dependent)).toThrow(
			/unregistered dependency/,
		);
	});

	it("refuses a thenable factory without promising an async build", () => {
		const Token = createToken<Promise<number>>("Thenable");

		const container = createContainer();

		container.register(
			Token,

			() => Promise.resolve(1) as unknown as Promise<number>,
		);

		expect(() => container.get(Token)).toThrow(/thenable/);

		expect(() => container.get(Token)).not.toThrow(/build\(\)/);
	});

	it("freezes registration but keeps resolution working", () => {
		const Token = createToken<number>("Frozen");

		const container = createContainer();

		container.register(Token, () => 7);

		container.freeze();

		expect(() => container.register(Token, () => 8)).toThrow(/frozen/);

		expect(container.get(Token)).toBe(7);
	});

	it("has() reports registration without constructing", () => {
		const Token = createToken<number>("Probe");

		let Calls = 0;

		const container = createContainer();

		container.register(Token, () => {
			Calls += 1;

			return 1;
		});

		expect(container.has(Token)).toBe(true);

		expect(Calls).toBe(0);
	});
});

describe("Mutable container", () => {
	it("overrides a base service lazily", () => {
		const Token = createToken<number>("Overridden");

		let BaseCalls = 0;

		let OverrideCalls = 0;

		const base = createContainer();

		base.register(Token, () => {
			BaseCalls += 1;

			return 1;
		});

		const container = createMutableContainer(base);

		container.register(Token, () => {
			OverrideCalls += 1;

			return 2;
		});

		expect(OverrideCalls).toBe(0);

		expect(container.get(Token)).toBe(2);

		expect(OverrideCalls).toBe(1);

		expect(BaseCalls).toBe(0);
	});

	it("resolves an override dependency from the base container", () => {
		const Dependency = createToken<number>("BaseDep");

		const Service = createToken<number>("OverriddenService");

		const base = createContainer();

		base.register(Dependency, () => 10);

		const container = createMutableContainer(base);

		container.register(Service, () => 5, { deps: [Dependency] });

		expect(container.get(Service)).toBe(5);
	});

	it("falls through to the base for an unoverridden token", () => {
		const Token = createToken<number>("BaseOnly");

		const base = createContainer();

		base.register(Token, () => 3);

		expect(createMutableContainer(base).get(Token)).toBe(3);
	});

	it("invalidates resolved dependents when an override is re-registered", () => {
		const Dependency = createToken<number>("MutableDependency");

		const Dependent = createToken<number>("MutableDependent");

		const base = createContainer();

		base.register(Dependency, () => 1);

		const container = createMutableContainer(base);

		container.register(Dependency, () => 10);

		container.register(
			Dependent,

			() => container.get(Dependency) * 2,

			{ deps: [Dependency] },
		);

		expect(container.get(Dependent)).toBe(20);

		container.register(Dependency, () => 20);

		expect(container.get(Dependency)).toBe(20);

		expect(container.get(Dependent)).toBe(40);
	});

	it("invalidates a dependent resolved before its dependency is overridden", () => {
		const Dependency = createToken<number>("LateDependency");

		const Dependent = createToken<number>("LateDependent");

		const base = createContainer();

		base.register(Dependency, () => 1);

		const container = createMutableContainer(base);

		container.register(
			Dependent,

			() => container.get(Dependency) + 1,

			{ deps: [Dependency] },
		);

		expect(container.get(Dependent)).toBe(2);

		container.register(Dependency, () => 9);

		expect(container.get(Dependent)).toBe(10);
	});
});
