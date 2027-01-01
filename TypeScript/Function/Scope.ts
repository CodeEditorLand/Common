/**
 * # Common/TypeScript/Function/Scope.ts: one typed cancellation/disposal scope tree (TS mirror of Hosted::Time::Scope).
 *
 * @module Function/Scope
 *
 * ## Contract
 *
 * - `CreateScope(Clock?)` returns a root `CancellationScope`; `Child()` creates a nested child. A parent cancellation cancels every descendant with the same typed `CancellationReason`; cancelling a child never affects its parent or siblings; a child created after its parent was cancelled is born cancelled with the parent's reason.
 * - `Cancel()` is `CancelWith("Requested")`; `CancelWith(Reason)` records the first reason, aborts the scope's `AbortSignal` with that reason, wakes every `Wait()` with that reason, cancels descendants and runs every registered cleanup exactly once. A second cancellation returns `false` and changes nothing. `Dispose()` is `CancelWith("Disposed")`.
 * - `SetDeadline(AfterMs)` sets a monotonic deadline measured on the injected `Clock.Uptime()` (wall-clock jumps never move it) and schedules one timer through `ScheduleTimeout` on that clock. Children inherit the tightest deadline of their ancestors; `Remaining()` reports the time left and `Check()`/`IsCancelled()`/`Reason()` expire an elapsed deadline by cancelling the owning node with `"Deadline"` and propagating to its subtree.
 * - `Defer(Cleanup)` registers a cleanup and returns a `CleanupGuard`: the cleanup runs once, in LIFO order, when the scope is cancelled or disposed; `CleanupGuard.Run()` runs it now; `Disarm()` drops it without running; a guard registered on an already-cancelled scope runs immediately. A guard dropped by garbage collection does not run (JavaScript has no deterministic drop); call `Run`, `Disarm`, `Cancel` or `Dispose`.
 * - `Wait()` resolves with the typed reason; `Cancelled()` resolves when cancelled; `Signal` is an `AbortSignal` aborted with the same reason for existing `AbortSignal` consumers.
 * - `Snapshot()` returns `Container<CancellationSnapshotKind>` whose `Body` reports `Cancelled`, `Reason`, `Remaining`, `Children`, `Cleanups` and `Depth`.
 *
 * ## Limits
 *
 * - Cooperative only: cancellation never interrupts code that does not await `Wait`/`Cancelled`, listen to `Signal`, or poll `Check`/`IsCancelled`.
 * - Cleanup closures run outside any state mutation, children before parents; a cleanup that throws propagates out of the cancellation call after its slot was taken.
 * - Reason is first-writer-wins; a later `CancelWith` cannot refine the reason of an already-cancelled scope.
 * - In-memory only; deadlines use the injected clock's monotonic `Uptime()`, not wall time.
 */

import type { Container, Kind, NoFacets } from "../Interface/Container.js";
import {
	ScheduleTimeout,
	SystemClock,
	type Clock,
	type Timer,
} from "./Clock.js";
import { CreateContainer } from "./Container.js";

/** Why a scope was cancelled; mirrors Rust `Hosted::Time::Cancel_Reason`. */
export type CancellationReason =
	| "Requested"
	| "Deadline"
	| "Disposed"
	| "Shutdown"
	| "Superseded"
	| "Overloaded"
	| "External";

/** Armed cleanup guard returned by `CancellationScope.Defer`. */
export interface CleanupGuard {
	/** Removes the cleanup without running it; returns whether it was armed. */
	Disarm(): boolean;

	/** Runs the cleanup immediately; returns whether it ran now. */
	Run(): boolean;

	/** Whether the cleanup is still armed and unclaimed. */
	IsArmed(): boolean;
}

/** Typed body of one immutable scope observation snapshot Container row. */
export interface CancellationSnapshotBody {
	/** Whether the node is cancelled (including deadline expiry). */
	readonly Cancelled: boolean;

	/** Typed cancellation reason, when cancelled. */
	readonly Reason: CancellationReason | undefined;

	/** Milliseconds left before the tightest deadline. */
	readonly Remaining: number | undefined;

	/** Number of live direct children. */
	readonly Children: number;

	/** Number of cleanup slots still registered. */
	readonly Cleanups: number;

	/** Depth in the tree (root is zero). */
	readonly Depth: number;
}

/** Kind schema of one scope observation snapshot Container row. */
export interface CancellationSnapshotKind extends Kind {
	readonly Body: CancellationSnapshotBody;

	readonly Name: "CancellationSnapshot";

	readonly Facets: NoFacets;
}

/** Immutable observation snapshot of one scope node as a Container row. */
export type CancellationSnapshot = Container<CancellationSnapshotKind>;

/** One node of the typed cancellation/disposal tree. */
export interface CancellationScope {
	/** Signal aborted with the typed reason when this scope is cancelled. */
	readonly Signal: AbortSignal;

	/** Creates a child scope nested under this one. */
	Child(): CancellationScope;

	/** Returns the parent scope, if this node is not a root. */
	Parent(): CancellationScope | undefined;

	/** Cancels with `"Requested"`; `true` only for the first cancellation. */
	Cancel(): boolean;

	/** Cancels with `Reason`; `true` only for the first cancellation. */
	CancelWith(Reason: CancellationReason): boolean;

	/** Cancels with `"Disposed"` and runs every cleanup. */
	Dispose(): boolean;

	/** Sets this node's own monotonic deadline to `AfterMs` from the clock's uptime. */
	SetDeadline(AfterMs: number): void;

	/** Milliseconds left before the tightest deadline. */
	Remaining(): number | undefined;

	/** Whether the tightest deadline has elapsed. */
	Expired(): boolean;

	/** Expires an elapsed deadline and returns the typed reason, or `undefined`. */
	Check(): CancellationReason | undefined;

	/** Whether this scope or an ancestor has been cancelled. */
	IsCancelled(): boolean;

	/** The typed cancellation reason, or `undefined` while live. */
	Reason(): CancellationReason | undefined;

	/** Resolves with the typed reason when the scope is cancelled. */
	Wait(): Promise<CancellationReason>;

	/** Resolves when the scope is cancelled, discarding the reason. */
	Cancelled(): Promise<void>;

	/** Registers a cleanup that runs once when the scope is cancelled or disposed. */
	Defer(Cleanup: () => void): CleanupGuard;

	/** Number of registered cleanup slots still owned by this scope. */
	CleanupCount(): number;

	/** Number of live direct children. */
	ChildrenCount(): number;

	/** Depth of this node in the tree (a root has depth zero). */
	Depth(): number;

	/** Immutable observation snapshot of this node. */
	Snapshot(): CancellationSnapshot;
}

/** Mutable state of one scope node. */
type NodeState = {
	Cancelled: CancellationReason | undefined;

	Deadline: number | undefined;

	Cleanups: CleanupSlot[];

	NextCleanup: number;
};

/** One cleanup slot shared between a scope and its guard. */
type CleanupSlot = {
	ID: number;

	Callback: (() => void) | undefined;
};

/** One scope node. */
type Node = {
	State: NodeState;

	Controller: AbortController;

	Clock: Clock;

	Parent: Node | undefined;

	Children: Set<Node>;

	Timer: Timer | undefined;

	Waiters: Array<(Reason: CancellationReason) => void>;

	Handle: CancellationScope | undefined;
};

/** Create one uncancelled node. */
const CreateNode = (Clock: Clock, Parent: Node | undefined): Node => ({
	Children: new Set<Node>(),
	Clock,
	Controller: new AbortController(),
	Handle: undefined,
	Parent,
	State: {
		Cancelled: undefined,
		Cleanups: [],
		Deadline: undefined,
		NextCleanup: 0,
	},
	Timer: undefined,
	Waiters: [],
});

/** Normalize a deadline to a finite non-negative number of milliseconds. */
const NormalizeDelay = (Milliseconds: number): number =>
	Number.isFinite(Milliseconds) && Milliseconds > 0 ? Milliseconds : 0;

/** Cancel one node, its descendants and run cleanups once in LIFO order. */
const Finish = (Node: Node, Reason: CancellationReason): boolean => {
	if (Node.State.Cancelled !== undefined) return false;

	Node.State.Cancelled = Reason;

	Node.Timer?.Cancel();

	Node.Timer = undefined;

	const Cleanups = Node.State.Cleanups.splice(0).reverse();

	for (const Child of [...Node.Children]) Finish(Child, Reason);

	try {
		Node.Controller.abort(Reason);
	} catch {
		/* swallow-policy: justified host without abort reason support */
	}

	const Waiters = Node.Waiters.splice(0);

	for (const Resolve of Waiters) Resolve(Reason);

	for (const Slot of Cleanups) {
		const Callback = Slot.Callback;

		Slot.Callback = undefined;

		if (Callback) Callback();
	}

	return true;
};

/** Tightest deadline among this node and its ancestors, with its owner. */
const DeadlineOwner = (
	Node: Node,
): { Owner: Node; Deadline: number } | undefined => {
	let Best: { Owner: Node; Deadline: number } | undefined;

	let Current: Node | undefined = Node;

	while (Current !== undefined) {
		const Deadline = Current.State.Deadline;

		if (
			Deadline !== undefined &&
			(Best === undefined || Deadline < Best.Deadline)
		) {
			Best = { Deadline, Owner: Current };
		}

		Current = Current.Parent;
	}

	return Best;
};

/** Milliseconds left before the tightest deadline, or `undefined`. */
const Remaining = (Node: Node): number | undefined => {
	const Tightest = DeadlineOwner(Node);

	if (Tightest === undefined) return undefined;

	return Math.max(0, Tightest.Deadline - Tightest.Owner.Clock.Uptime());
};

/** Expire an elapsed deadline and return the typed reason, or `undefined`. */
const Check = (Node: Node): CancellationReason | undefined => {
	if (Node.State.Cancelled !== undefined) return Node.State.Cancelled;

	let Ancestor = Node.Parent;

	while (Ancestor !== undefined) {
		if (Ancestor.State.Cancelled !== undefined) {
			Finish(Node, Ancestor.State.Cancelled);

			return Node.State.Cancelled;
		}

		Ancestor = Ancestor.Parent;
	}

	const Tightest = DeadlineOwner(Node);

	if (
		Tightest !== undefined &&
		Tightest.Owner.Clock.Uptime() >= Tightest.Deadline
	) {
		Finish(Tightest.Owner, "Deadline");

		return Node.State.Cancelled ?? "Deadline";
	}

	return undefined;
};

/** Depth of one node in the tree (a root has depth zero). */
const Depth = (Node: Node): number => {
	let Depth = 0;

	let Current = Node.Parent;

	while (Current !== undefined) {
		Depth += 1;

		Current = Current.Parent;
	}

	return Depth;
};

/** Build (or return the cached) handle for one node. */
const BuildHandle = (Node: Node): CancellationScope => {
	if (Node.Handle !== undefined) return Node.Handle;

	const Scope: CancellationScope = {
		Signal: Node.Controller.signal,

		Child(): CancellationScope {
			const ChildNode = CreateNode(Node.Clock, Node);

			Node.Children.add(ChildNode);

			const Child = BuildHandle(ChildNode);

			if (Node.State.Cancelled !== undefined) {
				Finish(ChildNode, Node.State.Cancelled);
			}

			return Child;
		},

		Parent(): CancellationScope | undefined {
			return Node.Parent === undefined
				? undefined
				: BuildHandle(Node.Parent);
		},

		Cancel(): boolean {
			return Finish(Node, "Requested");
		},

		CancelWith(Reason: CancellationReason): boolean {
			return Finish(Node, Reason);
		},

		Dispose(): boolean {
			return Finish(Node, "Disposed");
		},

		SetDeadline(AfterMs: number): void {
			const After = NormalizeDelay(AfterMs);

			Node.Timer?.Cancel();

			Node.Timer = undefined;

			Node.State.Deadline = Node.Clock.Uptime() + After;

			if (Node.State.Cancelled !== undefined) return;

			Node.Timer = ScheduleTimeout(
				Node.Clock,

				() => {
					Node.Timer = undefined;

					Check(Node);
				},

				After,
			);

			if (!Node.Timer.IsActive()) Node.Timer = undefined;
		},

		Remaining(): number | undefined {
			return Remaining(Node);
		},

		Expired(): boolean {
			return Remaining(Node) === 0;
		},

		Check(): CancellationReason | undefined {
			return Check(Node);
		},

		IsCancelled(): boolean {
			return Check(Node) !== undefined;
		},

		Reason(): CancellationReason | undefined {
			return Check(Node);
		},

		Wait(): Promise<CancellationReason> {
			const Known = Check(Node);

			if (Known !== undefined) return Promise.resolve(Known);

			return new Promise<CancellationReason>((Resolve) => {
				Node.Waiters.push(Resolve);
			});
		},

		async Cancelled(): Promise<void> {
			await Scope.Wait();
		},

		Defer(Cleanup: () => void): CleanupGuard {
			const Slot: CleanupSlot = {
				Callback: Cleanup,

				ID: Node.State.NextCleanup,
			};

			Node.State.NextCleanup += 1;

			if (Node.State.Cancelled !== undefined) {
				const Callback = Slot.Callback;

				Slot.Callback = undefined;

				if (Callback) Callback();

				return {
					Disarm: () => false,

					IsArmed: () => false,

					Run: () => false,
				};
			}

			Node.State.Cleanups.push(Slot);

			let Armed = true;

			const Remove = (): boolean => {
				const Index = Node.State.Cleanups.indexOf(Slot);

				if (Index < 0) return false;

				Node.State.Cleanups.splice(Index, 1);

				return true;
			};

			return {
				Disarm: () => {
					if (!Armed) return false;

					Armed = false;

					const Removed = Remove();

					Slot.Callback = undefined;

					return Removed;
				},

				IsArmed: () => Armed && Slot.Callback !== undefined,

				Run: () => {
					if (!Armed) return false;

					Armed = false;

					Remove();

					const Callback = Slot.Callback;

					Slot.Callback = undefined;

					if (Callback) {
						Callback();

						return true;
					}

					return false;
				},
			};
		},

		CleanupCount(): number {
			return Node.State.Cleanups.length;
		},

		ChildrenCount(): number {
			return Node.Children.size;
		},

		Depth(): number {
			return Depth(Node);
		},

		Snapshot(): CancellationSnapshot {
			const Reason = Check(Node);

			const DepthValue = Depth(Node);

			return CreateContainer<CancellationSnapshotKind>(
				`CancellationSnapshot:${DepthValue}`,

				{
					Cancelled: Reason !== undefined,

					Children: Node.Children.size,

					Cleanups: Node.State.Cleanups.length,

					Depth: DepthValue,

					Reason,

					Remaining: Remaining(Node),
				},
			);
		},
	};

	Node.Handle = Scope;

	return Scope;
};

/** Create an uncancelled root scope over `Clock` (default `SystemClock`). */
export const CreateScope = (Clock: Clock = SystemClock): CancellationScope =>
	BuildHandle(CreateNode(Clock, undefined));
