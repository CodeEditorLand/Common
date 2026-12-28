/**
 * # Common/tests/Scope.test.ts: deterministic contract tests for the typed cancellation/disposal scope tree.
 *
 * @module Common/tests/Scope.test
 *
 * ## Contract
 *
 * - `CancelWith` propagates the typed reason to every descendant, leaves parent/siblings/other trees untouched, keeps the first reason and makes later children born cancelled.
 * - `SetDeadline` is measured on the injected `Clock.Uptime()` (a backward wall jump changes nothing), inherits through children created later, picks the tightest deadline and expires the owning subtree with `"Deadline"`.
 * - `Defer` cleanup guards run once in LIFO order on cancellation, `Disarm` drops one without running, `Run` runs one now and a guard registered on an already-cancelled scope runs immediately.
 * - `Wait`/`Cancelled` resolve with the typed reason, `Signal` is aborted with that reason and a cleanup closes a reply channel so no late reply is delivered.
 * - `MUST` fail on any violation; no silent skip.
 *
 * ## Limits
 *
 * - Uses `CreateManualClock` only; nothing reads the host clock.
 */

import { describe, expect, it } from "vitest";

import { CreateManualClock } from "../TypeScript/Function/Clock.js";

import { CreateScope } from "../TypeScript/Function/Scope.js";

describe("cancellation scope tree", () => {
	it("propagates cancellation and typed reasons to descendants only", () => {
		const Root = CreateScope();

		const Child = Root.Child();

		const Grandchild = Child.Child();

		const Sibling = Root.Child();

		const Other = CreateScope();

		const OtherChild = Other.Child();

		expect(Root.IsCancelled()).toBe(false);

		expect(Root.Depth()).toBe(0);

		expect(Child.Depth()).toBe(1);

		expect(Grandchild.Depth()).toBe(2);

		expect(Root.ChildrenCount()).toBe(2);

		expect(Child.Parent()).toBe(Root);

		// Cancelling a child never touches its parent, sibling or another tree.
		expect(Child.CancelWith("Superseded")).toBe(true);

		expect(Child.Reason()).toBe("Superseded");

		expect(Grandchild.Reason()).toBe("Superseded");

		expect(Root.IsCancelled()).toBe(false);

		expect(Sibling.IsCancelled()).toBe(false);

		expect(Other.IsCancelled()).toBe(false);

		expect(OtherChild.IsCancelled()).toBe(false);

		expect(Child.CancelWith("External")).toBe(false);

		expect(Child.Reason()).toBe("Superseded");

		// Parent cancellation reaches every descendant; first reason wins.
		expect(Root.CancelWith("Shutdown")).toBe(true);

		expect(Root.Reason()).toBe("Shutdown");

		expect(Sibling.Reason()).toBe("Shutdown");

		expect(Child.Reason()).toBe("Superseded");

		expect(Grandchild.Reason()).toBe("Superseded");

		expect(Other.IsCancelled()).toBe(false);

		expect(OtherChild.IsCancelled()).toBe(false);

		// A child born after cancellation is born cancelled.
		const Late = Root.Child();

		expect(Late.Reason()).toBe("Shutdown");

		expect(Late.Depth()).toBe(1);
	});

	it("expires monotonic deadlines on the injected clock and propagates", () => {
		const Clock = CreateManualClock(1_000);

		const Root = CreateScope(Clock);

		Root.SetDeadline(100);

		const Child = Root.Child();

		const Grandchild = Child.Child();

		const Sibling = Root.Child();

		expect(Root.Remaining()).toBe(100);

		expect(Child.Remaining()).toBe(100);

		Clock.Advance(40);

		expect(Grandchild.Remaining()).toBe(60);

		expect(Child.IsCancelled()).toBe(false);

		// A backward wall-clock jump must not move the monotonic deadline.
		Clock.SetWallMillis(1);

		expect(Child.Remaining()).toBe(60);

		expect(Root.IsCancelled()).toBe(false);

		Clock.Advance(60);

		// The scheduled timer expired the owner and propagated.
		expect(Root.Reason()).toBe("Deadline");

		expect(Child.Reason()).toBe("Deadline");

		expect(Grandchild.Reason()).toBe("Deadline");

		expect(Sibling.Reason()).toBe("Deadline");

		expect(Grandchild.Remaining()).toBe(0);

		expect(Root.Snapshot().Cancelled).toBe(true);
	});

	it("inherits a deadline set after child creation and honours the tightest", () => {
		const Clock = CreateManualClock(0);

		const Root = CreateScope(Clock);

		const Child = Root.Child();

		const Grandchild = Child.Child();

		const Sibling = Root.Child();

		Root.SetDeadline(50);

		expect(Child.Remaining()).toBe(50);

		Child.SetDeadline(10);

		expect(Child.Remaining()).toBe(10);

		expect(Grandchild.Remaining()).toBe(10);

		expect(Sibling.Remaining()).toBe(50);

		Clock.Advance(10);

		expect(Grandchild.Check()).toBe("Deadline");

		expect(Child.Reason()).toBe("Deadline");

		expect(Root.IsCancelled()).toBe(false);

		expect(Sibling.IsCancelled()).toBe(false);

		Clock.Advance(40);

		expect(Sibling.Check()).toBe("Deadline");

		expect(Root.Reason()).toBe("Deadline");
	});

	it("runs cleanup guards once in LIFO order and honours Disarm/Run", () => {
		const Events: string[] = [];

		const Root = CreateScope();

		const First = Root.Defer(() => Events.push("first"));

		const Second = Root.Defer(() => Events.push("second"));

		const Disarmed = Root.Defer(() => Events.push("disarmed"));

		expect(Root.CleanupCount()).toBe(3);

		expect(Disarmed.Disarm()).toBe(true);

		expect(Root.CleanupCount()).toBe(2);

		expect(Root.Cancel()).toBe(true);

		expect(Root.Cancel()).toBe(false);

		expect(Events).toEqual(["second", "first"]);

		// Guards after cancellation must not run cleanups again.
		expect(First.Run()).toBe(false);

		expect(Second.IsArmed()).toBe(false);

		expect(Root.CleanupCount()).toBe(0);

		// Run runs an armed guard now.
		const Now = Root.Defer(() => Events.push("late"));

		expect(Now.IsArmed()).toBe(false);

		expect(Events).toEqual(["second", "first", "late"]);

		// A guard registered on a live scope runs when Run is called.
		const Live = CreateScope();

		const Guard = Live.Defer(() => Events.push("now"));

		expect(Guard.IsArmed()).toBe(true);

		expect(Guard.Run()).toBe(true);

		expect(Events).toEqual(["second", "first", "late", "now"]);

		expect(Live.CleanupCount()).toBe(0);
	});

	it("resolves Wait with the typed reason and closes the reply channel", async () => {
		const Root = CreateScope();

		const Child = Root.Child();

		const Waiting = Child.Wait();

		let Delivered = false;

		let Closed = false;

		const Reply = (): boolean => {
			if (Closed) return false;

			Delivered = true;

			return true;
		};

		const Guard = Root.Defer(() => {
			Closed = true;
		});

		Root.CancelWith("Superseded");

		await expect(Waiting).resolves.toBe("Superseded");

		await expect(Child.Cancelled()).resolves.toBeUndefined();

		expect(Child.Signal.aborted).toBe(true);

		expect(Child.Signal.reason).toBe("Superseded");

		expect(Guard.IsArmed()).toBe(false);

		// The cancelled owner's cleanup closed the reply channel; no late reply.
		expect(Reply()).toBe(false);

		expect(Delivered).toBe(false);
	});

	it("reports snapshot state and disposes the subtree", () => {
		const Root = CreateScope();

		const Child = Root.Child();

		const Guard = Root.Defer(() => {});

		const Before = Root.Snapshot();

		expect(Before).toEqual({
			Cancelled: false,
			Children: 1,
			Cleanups: 1,
			Depth: 0,
			Reason: undefined,
			Remaining: undefined,
		});

		expect(Root.Dispose()).toBe(true);

		const After = Root.Snapshot();

		expect(After.Cancelled).toBe(true);

		expect(After.Reason).toBe("Disposed");

		expect(After.Children).toBe(1);

		expect(After.Cleanups).toBe(0);

		expect(Guard.IsArmed()).toBe(false);

		expect(Child.Reason()).toBe("Disposed");
	});
});
