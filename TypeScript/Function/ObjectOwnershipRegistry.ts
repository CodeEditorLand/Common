/**
 * # ObjectOwnershipRegistry: the TypeScript mirror of `Hosted::Object::Registry`
 *
 * ## Contract
 *
 * - One ordered ownership ledger keyed by the generated `<Family>:<ID>` key:
 *   one owner per object, exclusive `Register`, same-owner `Upsert`/`Update`,
 *   owner-only `Dispose`, ownerless `Release`, owner-scope `DisposeOwner`,
 *   unique DOM handle association through `AttachDom`/`DetachDom`, and
 *   `AuditDom` reporting observed DOM handles with no registered owner
 *   (orphans), registered handles not observed and duplicate observed
 *   handles.
 * - This is the single TypeScript runtime ownership ledger. The generated
 *   `ProviderRegistrationBroker` (`Element/Common/TypeScript/Generated/
 *   ProviderRegistration/ProviderRegistration.ts`) is the typed provider-key
 *   adapter over it: the provider key is hex-encoded as the opaque object ID
 *   and the broker write generation is the payload, mirroring Rust
 *   `Hosted::Registration::Broker` over `Hosted::Object::Registry<u64>`.
 * - Family slugs, id shapes and DOM handles come from the generated
 *   `ObjectOwnership` contract; this module never keeps a local family list.
 *   Ledger key validation mirrors `Hosted::Object::Key::Is_Valid` (a
 *   lowercase kebab family slug plus a non-empty printable id without
 *   whitespace, control characters or path separators); the generated
 *   `ObjectOwnershipIDValid`/`ObjectOwnershipDomID` own per-family id-shape
 *   and DOM handle rules for callers that mint DOM handles.
 * - Receipts carry `Created` (`false` on same-owner updates, `true` on the
 *   first registration) and the monotonic registration `Sequence`.
 * - Rejections are values (`{ Ok: false, Rejection }`), never thrown; `Code`
 *   maps to the existing `common.provider.registration` /
 *   `common.argument.invalid` codes.
 *
 * ## Limits
 *
 * - In-memory only; payload values stay with their runtime registries and are
 *   stored here as opaque `Value`.
 * - The ledger does not observe the DOM; the caller supplies the observed
 *   handles.
 */

import {
	ObjectOwnershipKey,
	ObjectOwnershipRowOf,
	type ObjectOwnershipFamily,
} from "../Generated/ObjectOwnership.js";

import { ErrorCode } from "./ErrorTaxonomy/Constants.js";

/** One registered object. */
export type ObjectOwnershipEntry<Value = unknown> = {
	readonly Family: ObjectOwnershipFamily;

	readonly ID: string;

	readonly Key: string;

	readonly Owner: string;

	readonly Value: Value;

	readonly DomHandle: string | undefined;

	readonly Sequence: number;
};

/** Answer to a successful register or update. */
export type ObjectOwnershipReceipt = {
	readonly Key: string;

	readonly Owner: string;

	readonly Sequence: number;

	readonly Created: boolean;
};

/** Typed refusal of one ownership operation. */
export type ObjectOwnershipRejection =
	| {
			readonly Code: typeof ErrorCode.ProviderRegistration;

			readonly Kind: "Duplicate";

			readonly Family: string;

			readonly ID: string;

			readonly ExistingOwner: string;

			readonly AttemptingOwner: string;
	  }
	| {
			readonly Code: typeof ErrorCode.ProviderRegistration;

			readonly Kind: "NotOwner";

			readonly Family: string;

			readonly ID: string;

			readonly ExistingOwner: string;

			readonly AttemptingOwner: string;
	  }
	| {
			readonly Code: typeof ErrorCode.ProviderRegistration;

			readonly Kind: "Unknown";

			readonly Family: string;

			readonly ID: string;
	  }
	| {
			readonly Code: typeof ErrorCode.ProviderRegistration;

			readonly Kind: "DomConflict";

			readonly Handle: string;

			readonly ExistingKey: string;

			readonly AttemptingKey: string;
	  }
	| {
			readonly Code: typeof ErrorCode.InvalidArgument;

			readonly Kind: "InvalidKey";

			readonly Family: string;

			readonly ID: string;
	  }
	| {
			readonly Code: typeof ErrorCode.InvalidArgument;

			readonly Kind: "InvalidOwner";

			readonly Owner: string;
	  }
	| {
			readonly Code: typeof ErrorCode.InvalidArgument;

			readonly Kind: "InvalidDom";

			readonly Handle: string;
	  };

/** Result of one ownership operation. */
export type ObjectOwnershipOutcome<Value> =
	| { readonly Ok: true; readonly Value: Value }
	| { readonly Ok: false; readonly Rejection: ObjectOwnershipRejection };

/** Lifetime counters of one registry. */
export type ObjectOwnershipCounters = {
	readonly Registrations: number;

	readonly Updates: number;

	readonly Disposals: number;

	readonly DuplicatesRefused: number;

	readonly OrphansDetected: number;
};

/** Result of one DOM-handle audit. */
export type ObjectOwnershipDomAudit = {
	readonly Orphans: readonly string[];

	readonly Missing: readonly string[];

	readonly Duplicates: readonly string[];
};

/** One ordered ownership ledger. */
export class ObjectOwnershipRegistry<Value = unknown> {
	private readonly Items = new Map<string, ObjectOwnershipEntry<Value>>();

	private readonly DomHandles = new Map<string, string>();

	private SequenceState = 0;

	private CountersState = {
		Disposals: 0,

		DuplicatesRefused: 0,

		OrphansDetected: 0,

		Registrations: 0,

		Updates: 0,
	};

	/** Registers a new object exclusively. */
	Register(
		Family: ObjectOwnershipFamily,

		ID: string,

		Owner: string,

		Value: Value,
	): ObjectOwnershipOutcome<ObjectOwnershipReceipt> {
		const Key = ObjectOwnershipKey(Family, ID);

		if (!OwnershipKeyValid(Family, ID)) {
			return {
				Ok: false,

				Rejection: {
					Code: ErrorCode.InvalidArgument,

					Family,

					ID,

					Kind: "InvalidKey",
				},
			};
		}

		if (!OwnerIsValid(Owner)) {
			return {
				Ok: false,

				Rejection: {
					Code: ErrorCode.InvalidArgument,

					Kind: "InvalidOwner",

					Owner,
				},
			};
		}

		const Existing = this.Items.get(Key);

		if (Existing !== undefined) {
			this.CountersState = {
				...this.CountersState,

				DuplicatesRefused: this.CountersState.DuplicatesRefused + 1,
			};

			return {
				Ok: false,

				Rejection: {
					AttemptingOwner: Owner,

					Code: ErrorCode.ProviderRegistration,

					ExistingOwner: Existing.Owner,

					Family,

					ID,

					Kind: "Duplicate",
				},
			};
		}

		this.SequenceState += 1;

		const Entry: ObjectOwnershipEntry<Value> = {
			DomHandle: undefined,

			Family,

			ID,

			Key,

			Owner,

			Sequence: this.SequenceState,

			Value,
		};

		this.Items.set(Key, Entry);

		this.CountersState = {
			...this.CountersState,

			Registrations: this.CountersState.Registrations + 1,
		};

		return {
			Ok: true,
			Value: { Created: true, Key, Owner, Sequence: Entry.Sequence },
		};
	}

	/** Registers the object or replaces the value of the same owner. */
	Upsert(
		Family: ObjectOwnershipFamily,

		ID: string,

		Owner: string,

		Value: Value,
	): ObjectOwnershipOutcome<ObjectOwnershipReceipt> {
		const Key = ObjectOwnershipKey(Family, ID);

		if (!OwnershipKeyValid(Family, ID)) {
			return {
				Ok: false,

				Rejection: {
					Code: ErrorCode.InvalidArgument,

					Family,

					ID,

					Kind: "InvalidKey",
				},
			};
		}

		if (!OwnerIsValid(Owner)) {
			return {
				Ok: false,

				Rejection: {
					Code: ErrorCode.InvalidArgument,

					Kind: "InvalidOwner",

					Owner,
				},
			};
		}

		const Existing = this.Items.get(Key);

		if (Existing !== undefined) {
			if (Existing.Owner !== Owner) {
				this.CountersState = {
					...this.CountersState,

					DuplicatesRefused: this.CountersState.DuplicatesRefused + 1,
				};

				return {
					Ok: false,

					Rejection: {
						AttemptingOwner: Owner,

						Code: ErrorCode.ProviderRegistration,

						ExistingOwner: Existing.Owner,

						Family,

						ID,

						Kind: "Duplicate",
					},
				};
			}

			this.Items.set(Key, { ...Existing, Value });

			this.CountersState = {
				...this.CountersState,

				Updates: this.CountersState.Updates + 1,
			};

			return {
				Ok: true,

				Value: {
					Created: false,
					Key,
					Owner,
					Sequence: Existing.Sequence,
				},
			};
		}

		return this.Register(Family, ID, Owner, Value);
	}

	/** Replaces the value of an object owned by `Owner`. */
	Update(
		Family: ObjectOwnershipFamily,

		ID: string,

		Owner: string,

		Value: Value,
	): ObjectOwnershipOutcome<ObjectOwnershipReceipt> {
		const Key = ObjectOwnershipKey(Family, ID);

		const Existing = this.Items.get(Key);

		if (Existing === undefined) {
			return {
				Ok: false,

				Rejection: {
					Code: ErrorCode.ProviderRegistration,

					Family,

					ID,

					Kind: "Unknown",
				},
			};
		}

		if (Existing.Owner !== Owner) {
			return {
				Ok: false,

				Rejection: {
					AttemptingOwner: Owner,

					Code: ErrorCode.ProviderRegistration,

					ExistingOwner: Existing.Owner,

					Family,

					ID,

					Kind: "NotOwner",
				},
			};
		}

		this.Items.set(Key, { ...Existing, Value });

		this.CountersState = {
			...this.CountersState,

			Updates: this.CountersState.Updates + 1,
		};

		return {
			Ok: true,
			Value: {
				Created: false,
				Key,
				Owner,
				Sequence: Existing.Sequence,
			},
		};
	}

	/** Removes an object when `Owner` is its owner. */
	Dispose(
		Family: ObjectOwnershipFamily,

		ID: string,

		Owner: string,
	): ObjectOwnershipOutcome<ObjectOwnershipEntry<Value>> {
		const Key = ObjectOwnershipKey(Family, ID);

		const Existing = this.Items.get(Key);

		if (Existing === undefined) {
			return {
				Ok: false,

				Rejection: {
					Code: ErrorCode.ProviderRegistration,

					Family,

					ID,

					Kind: "Unknown",
				},
			};
		}

		if (Existing.Owner !== Owner) {
			return {
				Ok: false,

				Rejection: {
					AttemptingOwner: Owner,

					Code: ErrorCode.ProviderRegistration,

					ExistingOwner: Existing.Owner,

					Family,

					ID,

					Kind: "NotOwner",
				},
			};
		}

		this.Items.delete(Key);

		if (Existing.DomHandle !== undefined)
			this.DomHandles.delete(Existing.DomHandle);

		this.CountersState = {
			...this.CountersState,

			Disposals: this.CountersState.Disposals + 1,
		};

		return { Ok: true, Value: Existing };
	}

	/** Removes every object owned by `Owner`. */
	DisposeOwner(Owner: string): number {
		let Removed = 0;

		for (const [Key, Entry] of [...this.Items.entries()]) {
			if (Entry.Owner !== Owner) continue;

			this.Items.delete(Key);

			if (Entry.DomHandle !== undefined)
				this.DomHandles.delete(Entry.DomHandle);

			Removed += 1;
		}

		this.CountersState = {
			...this.CountersState,

			Disposals: this.CountersState.Disposals + Removed,
		};

		return Removed;
	}

	/** Removes an object without an owner check; used by an owning state on
	 * teardown. Returns the removed entry, if any. */
	Release(
		Family: ObjectOwnershipFamily,

		ID: string,
	): ObjectOwnershipEntry<Value> | undefined {
		const Key = ObjectOwnershipKey(Family, ID);

		const Removed = this.Items.get(Key);

		if (Removed === undefined) return undefined;

		this.Items.delete(Key);

		if (Removed.DomHandle !== undefined)
			this.DomHandles.delete(Removed.DomHandle);

		this.CountersState = {
			...this.CountersState,

			Disposals: this.CountersState.Disposals + 1,
		};

		return Removed;
	}

	/** Removes every entry and DOM association. */
	Clear(): number {
		const Removed = this.Items.size;

		this.Items.clear();

		this.DomHandles.clear();

		this.CountersState = {
			...this.CountersState,

			Disposals: this.CountersState.Disposals + Removed,
		};

		return Removed;
	}

	/** Associates a unique DOM handle with a registered object. */
	AttachDom(
		Family: ObjectOwnershipFamily,

		ID: string,

		Owner: string,

		Handle: string,
	): ObjectOwnershipOutcome<true> {
		const Key = ObjectOwnershipKey(Family, ID);

		const Existing = this.Items.get(Key);

		if (Existing === undefined) {
			return {
				Ok: false,

				Rejection: {
					Code: ErrorCode.ProviderRegistration,

					Family,

					ID,

					Kind: "Unknown",
				},
			};
		}

		if (Existing.Owner !== Owner) {
			return {
				Ok: false,

				Rejection: {
					AttemptingOwner: Owner,

					Code: ErrorCode.ProviderRegistration,

					ExistingOwner: Existing.Owner,

					Family,

					ID,

					Kind: "NotOwner",
				},
			};
		}

		if (!/^[A-Za-z0-9._:-]+$/.test(Handle)) {
			return {
				Ok: false,

				Rejection: {
					Code: ErrorCode.InvalidArgument,

					Handle,

					Kind: "InvalidDom",
				},
			};
		}

		const ExistingKey = this.DomHandles.get(Handle);

		if (ExistingKey !== undefined && ExistingKey !== Key) {
			return {
				Ok: false,

				Rejection: {
					AttemptingKey: Key,

					Code: ErrorCode.ProviderRegistration,

					ExistingKey,

					Handle,

					Kind: "DomConflict",
				},
			};
		}

		if (Existing.DomHandle !== undefined && Existing.DomHandle !== Handle) {
			this.DomHandles.delete(Existing.DomHandle);
		}

		this.DomHandles.set(Handle, Key);

		this.Items.set(Key, { ...Existing, DomHandle: Handle });

		return { Ok: true, Value: true };
	}

	/** Removes the DOM handle associated with a registered object. */
	DetachDom(
		Family: ObjectOwnershipFamily,

		ID: string,

		Owner: string,
	): ObjectOwnershipOutcome<string | undefined> {
		const Key = ObjectOwnershipKey(Family, ID);

		const Existing = this.Items.get(Key);

		if (Existing === undefined) {
			return {
				Ok: false,

				Rejection: {
					Code: ErrorCode.ProviderRegistration,

					Family,

					ID,

					Kind: "Unknown",
				},
			};
		}

		if (Existing.Owner !== Owner) {
			return {
				Ok: false,

				Rejection: {
					AttemptingOwner: Owner,

					Code: ErrorCode.ProviderRegistration,

					ExistingOwner: Existing.Owner,

					Family,

					ID,

					Kind: "NotOwner",
				},
			};
		}

		const Removed = Existing.DomHandle;

		if (Removed !== undefined) this.DomHandles.delete(Removed);

		this.Items.set(Key, { ...Existing, DomHandle: undefined });

		return { Ok: true, Value: Removed };
	}

	/** Returns the registered object under the family/id key. */
	Get(
		Family: ObjectOwnershipFamily,

		ID: string,
	): ObjectOwnershipEntry<Value> | undefined {
		return this.Items.get(ObjectOwnershipKey(Family, ID));
	}

	/** Reports whether an object is registered under the family/id key. */
	Contains(Family: ObjectOwnershipFamily, ID: string): boolean {
		return this.Items.has(ObjectOwnershipKey(Family, ID));
	}

	/** Returns the owner of the object under the family/id key. */
	OwnerOf(Family: ObjectOwnershipFamily, ID: string): string | undefined {
		return this.Items.get(ObjectOwnershipKey(Family, ID))?.Owner;
	}

	/** Returns the DOM handle associated with the object. */
	DomHandleOf(Family: ObjectOwnershipFamily, ID: string): string | undefined {
		return this.Items.get(ObjectOwnershipKey(Family, ID))?.DomHandle;
	}

	/** Returns every registered object in ascending key order. */
	Entries(): readonly ObjectOwnershipEntry<Value>[] {
		return [...this.Items.values()].sort((Left, Right) =>
			Left.Key < Right.Key ? -1 : Left.Key > Right.Key ? 1 : 0,
		);
	}

	/** Returns the number of registered objects. */
	Len(): number {
		return this.Items.size;
	}

	/** Reports whether the ledger holds no objects. */
	IsEmpty(): boolean {
		return this.Items.size === 0;
	}

	/** Returns how many objects `Owner` currently owns. */
	CountForOwner(Owner: string): number {
		return [...this.Items.values()].filter((Entry) => Entry.Owner === Owner)
			.length;
	}

	/** Returns how many objects the family currently owns. */
	CountForFamily(Family: ObjectOwnershipFamily): number {
		return [...this.Items.values()].filter(
			(Entry) => Entry.Family === Family,
		).length;
	}

	/** Returns the last issued registration instance sequence. */
	Sequence(): number {
		return this.SequenceState;
	}

	/** Returns a copy of the lifetime counters. */
	Counters(): ObjectOwnershipCounters {
		return { ...this.CountersState };
	}

	/** Compares observed DOM handles with the registered associations. */
	AuditDom(Observed: readonly string[]): ObjectOwnershipDomAudit {
		const Registered = new Set(this.DomHandles.keys());

		const Seen = new Map<string, number>();

		for (const Handle of Observed)
			Seen.set(Handle, (Seen.get(Handle) ?? 0) + 1);

		const Orphans = [...Seen.keys()]
			.filter((Handle) => !Registered.has(Handle))
			.sort();

		const Missing = [...Registered]
			.filter((Handle) => !Seen.has(Handle))
			.sort();

		const Duplicates = [...Seen.entries()]
			.filter(([, Count]) => Count > 1)
			.map(([Handle]) => Handle)
			.sort();

		this.CountersState = {
			...this.CountersState,

			OrphansDetected:
				this.CountersState.OrphansDetected + Orphans.length,
		};

		return { Duplicates, Missing, Orphans };
	}
}

/** Whether owner text is non-empty and printable. */
function OwnerIsValid(Owner: string): boolean {
	return Owner.trim().length > 0 && !/[\u0000-\u001f\u007f]/.test(Owner);
}

/** Whether `Family` is a lowercase kebab family slug (`Hosted::Object::Key::Family_Is_Valid`). */
function OwnershipFamilyValid(Family: string): boolean {
	return (
		Family.length > 0 &&
		!Family.startsWith("-") &&
		!Family.endsWith("-") &&
		/^[a-z0-9-]+$/.test(Family)
	);
}

/** Whether `ID` is non-empty printable text without whitespace or path separators (`Hosted::Object::Key::ID_Is_Valid`). */
function OwnershipIDValid(ID: string): boolean {
	return ID.length > 0 && !/[\s\/\\\u0000-\u001f\u007f-\u009f]/.test(ID);
}

/** Whether a ledger key mirrors `Hosted::Object::Key::Is_Valid`. */
function OwnershipKeyValid(Family: string, ID: string): boolean {
	return OwnershipFamilyValid(Family) && OwnershipIDValid(ID);
}

/** Whether the family contract row exists (re-exported for callers). */
export const ObjectOwnershipFamilyKnown = (
	Family: ObjectOwnershipFamily,
): boolean => ObjectOwnershipRowOf(Family) !== undefined;
