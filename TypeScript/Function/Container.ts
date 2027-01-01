/**
 * # Common/TypeScript/Function/Container: runtime constructors and validators for the Container/Carrier algebra.
 *
 * @module Function/Container
 *
 * ## Contract
 *
 * - `CreateContainer(NoticeID, Body, Slots?)` builds one Container row with
 *   default typed slots; `CreateNotice` is its alias. `CreateLink`,
 *   `CreateFacet`, `CreatePlaceholder` and `CreateChannel` build the canonical
 *   relation/facet/hole/channel rows from the same universal constructor.
 * - `CreateContainerRegistry` is the one typed registry view keyed by NoticeID;
 *   `CreateContainerGraph` is the stratified graph with Members/Children derived
 *   from Contains/PartOf Links and Link integrity validation (L2/L4/L7/L9).
 * - `ValidateContainer` checks identity, body, status and facet rows;
 *   `MeasureContainer` measures one Container as 1 C; `DescribeContainer`
 *   renders `<Kind>:<NoticeID>`; `ProjectContainer` projects the typed body.
 * - Measurement constructors `ToContainerCount`, `ToContainerWeight`,
 *   `CreateContainerRatio`, `CreateContainerQuantity`, `CreateContainerMeasure`,
 *   `CreateContainerRange` and `CreateContainerDelta` normalize every quantity
 *   to Container units (1 Container = 1 C).
 * - Closed enums are owned in Interface/Container; this module exposes the
 *   matching predicates `IsRelationMarker`, `IsNoticeFacet`,
 *   `IsPlaceholderState` and `IsNoticeStatus`.
 *
 * ## Limits
 *
 * - Pure constructors and in-memory views; no persistence, timers or transport.
 * - Atoms stay plain values; no runtime wrapper is added for primitive values.
 */

import {
	ChannelKind,
	NoticeFacet,
	NoticeStatus,
	PlaceholderState,
	RelationMarker,
	type Atom,
	type Carrier,
	type Channel,
	type ChannelNotice,
	type ChannelSubject,
	type Container,
	type ContainerCount,
	type ContainerDelta,
	type ContainerDimension,
	type ContainerGraph,
	type ContainerKind,
	type ContainerMeasure,
	type ContainerQuantity,
	type ContainerRange,
	type ContainerRatio,
	type ContainerRef,
	type ContainerScore,
	type ContainerWeight,
	type Entity,
	type EntityID,
	type Facet,
	type FacetKind,
	type FacetRow,
	type Facets,
	type Kind,
	type Link,
	type LinkFields,
	type Nest,
	type Notice,
	type NoticeID,
	type Placeholder,
	type PlaceholderFields,
	type PlaceholderKind,
	type PlaceholderState as PlaceholderStateType,
	type RelationMarker as RelationMarkerType,
	type RelationSubject,
	type Row,
	type Universe,
	type UniverseFields,
	type UniverseKind,
} from "../Interface/Container.js";

/** Cast a default or caller value into a generic slot type. */
const Slot = <Value>(Value: unknown): Value => Value as Value;

/** Normalize a count to a non-negative whole ContainerCount. */
export const ToContainerCount = (Value: number): ContainerCount =>
	Math.max(
		0,

		Math.trunc(Number.isFinite(Value) ? Value : 0),
	) as ContainerCount;

/** Normalize a weight to a non-negative ContainerWeight. */
export const ToContainerWeight = (Value: number): ContainerWeight =>
	Math.max(0, Number.isFinite(Value) ? Value : 0) as ContainerWeight;

/** Build a typed Container ratio; a zero denominator yields an undefined-free zero ratio. */
export const CreateContainerRatio = (
	Numerator: ContainerCount,

	Denominator: ContainerCount,
): ContainerRatio => ({ Denominator, Numerator });

/** Build a typed Container quantity in one closed dimension. */
export const CreateContainerQuantity = <
	Dimension extends ContainerDimension = ContainerDimension,
>(
	Dimension: Dimension,

	Count: ContainerCount,

	Weight: ContainerWeight = ToContainerWeight(0),
): ContainerQuantity<Dimension> => ({ Count, Dimension, Weight });

/** Build the canonical Container measure (1 C atom plus coverage/fulfillment/support score). */
export const CreateContainerMeasure = (
	Count: ContainerCount = ToContainerCount(1),

	Weight: ContainerWeight = ToContainerWeight(0),

	Coverage: ContainerRatio = CreateContainerRatio(
		ToContainerCount(0),

		ToContainerCount(0),
	),

	Fulfillment: ContainerRatio = CreateContainerRatio(
		ToContainerCount(0),

		ToContainerCount(0),
	),

	SupportScore: ContainerScore = { Score: 0, Weight: ToContainerWeight(0) },

	Disabled: ContainerCount = ToContainerCount(0),
): ContainerMeasure => ({
	Count,
	Coverage,
	Disabled,
	Fulfillment,
	SupportScore,
	Unit: "C",
	Weight,
});

/** Build an inclusive Container range/span/window. */
export const CreateContainerRange = (
	Start: number,

	End: number,
): ContainerRange => ({
	End: ToContainerCount(Math.max(Start, End)),
	Start: ToContainerCount(Math.min(Start, End)),
});

/** Build a typed weighted Container score. */
export const CreateContainerScore = (
	Score: number,

	Weight: ContainerWeight = ToContainerWeight(0),
): ContainerScore => ({ Score, Weight });

/** Build a typed Container delta. */
export const CreateContainerDelta = (
	Added: ContainerCount = ToContainerCount(0),

	Removed: ContainerCount = ToContainerCount(0),

	Changed: ContainerCount = ToContainerCount(0),
): ContainerDelta => ({ Added, Changed, Removed });

/** Default typed slot rows. */
export const DefaultRuleFields = () => ({
	Capability: "",
	Effect: "",
	Guard: "",
	Policy: "",
	Reply: "",
	Tier: "",
});

export const DefaultOriginFields = () => ({
	Certificate: "",
	Generator: "",
	Source: "",
	UpstreamDigest: "",
	UpstreamVersion: "",
});

export const DefaultContainerMeasure = (): ContainerMeasure =>
	CreateContainerMeasure();

export const DefaultContextFields = () => ({
	Profile: "",
	Scope: "",
	Session: "",
	Variant: "",
	Window: "",
});

export const DefaultLinkFields = (): LinkFields => ({
	Cardinality: "",
	Contains: "",
	Label: "",
	Order: 0,
	PartOf: "",
	Relation: RelationMarker.Contains,
	Role: "",
	Source: "",
	Target: "",
	Weight: ToContainerWeight(0),
});

export const DefaultAbilityFields = () => ({
	Authority: "",
	Capability: "",
	Gate: "",
	Tier: "",
});

export const DefaultViewFields = () => ({
	Kind: "",
	Owner: "",
	Projection: "",
	Selector: "",
});

export const DefaultStoreFields = () => ({
	Key: "",
	Kind: "",
	Owner: "",
	Shard: "",
	Version: "",
});

export const DefaultLayoutFields = () => ({
	Backing: "",
	Cursor: "",
	Kind: "",
	Shard: "",
});

export const DefaultWireFields = () => ({
	Codec: "",
	Direction: "",
	Framing: "",
	Transport: "",
});

export const DefaultShapeFields = () => ({
	Kind: "",
	Name: "",
	Pattern: "",
	Signature: "",
});

export const DefaultChannel = (): Channel => ({
	Ack: "",
	Backpressure: "",
	ChannelID: "",
	ChannelKind: ChannelKind.Channel,
	Codec: "",
	Compression: "",
	Correlation: "",
	Direction: "",
	Dispatch: "",
	Event: "",
	Filter: "",
	Message: "",
	Ordering: "",
	Policy: "",
	Priority: "",
	Reply: "",
	Retention: "",
	Route: "",
	Scope: "",
	Sequence: 0,
	Subscriber: "",
	Table: "",
	TransportHint: "",
	Wire: "",
});

/** Optional typed slot overrides for CreateContainer. */
export interface ContainerSlots<Subject extends Kind = Kind> {
	readonly Status?: Subject["Status"];

	readonly Authority?: Subject["Authority"];

	readonly Rule?: Subject["Rule"];

	readonly Origin?: Subject["Origin"];

	readonly Measure?: Subject["Measure"];

	readonly Context?: Subject["Context"];

	readonly Channel?: Subject["Channel"];

	readonly Link?: Subject["Link"];

	readonly Ability?: Subject["Ability"];

	readonly View?: Subject["View"];

	readonly Store?: Subject["Store"];

	readonly Layout?: Subject["Layout"];

	readonly Wire?: Subject["Wire"];

	readonly Shape?: Subject["Shape"];

	readonly Facets?: Subject["Facets"];
}

/** Build one Container row with defaults for every slot not supplied. */
export const CreateContainer = <Subject extends Kind>(
	NoticeID: NoticeID,

	Body: Subject["Body"],

	Slots: ContainerSlots<Subject> = {},
): Container<Subject> => ({
	Ability: Slot<Subject["Ability"]>(Slots.Ability ?? DefaultAbilityFields()),
	Authority: Slot<Subject["Authority"]>(Slots.Authority ?? ""),
	Body,
	Channel: Slot<Subject["Channel"]>(Slots.Channel ?? DefaultChannel()),
	Context: Slot<Subject["Context"]>(Slots.Context ?? DefaultContextFields()),
	Facets: Slot<Subject["Facets"]>(Slots.Facets ?? []),
	Layout: Slot<Subject["Layout"]>(Slots.Layout ?? DefaultLayoutFields()),
	Link: Slot<Subject["Link"]>(Slots.Link ?? DefaultLinkFields()),
	Measure: Slot<Subject["Measure"]>(
		Slots.Measure ?? DefaultContainerMeasure(),
	),
	NoticeID,
	Origin: Slot<Subject["Origin"]>(Slots.Origin ?? DefaultOriginFields()),
	Rule: Slot<Subject["Rule"]>(Slots.Rule ?? DefaultRuleFields()),
	Shape: Slot<Subject["Shape"]>(Slots.Shape ?? DefaultShapeFields()),
	Status: Slot<Subject["Status"]>(Slots.Status ?? NoticeStatus.Declared),
	Store: Slot<Subject["Store"]>(Slots.Store ?? DefaultStoreFields()),
	View: Slot<Subject["View"]>(Slots.View ?? DefaultViewFields()),
	Wire: Slot<Subject["Wire"]>(Slots.Wire ?? DefaultWireFields()),
});

/** Notice alias of CreateContainer (Item view of the same universal row). */
export const CreateNotice = CreateContainer;

/** Build one typed relation row: Link<R> = Container<RelationSubject<R>>. */
export const CreateLink = <R extends RelationMarkerType = RelationMarkerType>(
	Source: string,

	Target: string,

	Relation: R,

	Fields: Partial<LinkFields> = {},

	Slots: ContainerSlots<RelationSubject<R>> = {},
): Link<R> =>
	CreateContainer<RelationSubject<R>>(
		`${Relation}:${Source}->${Target}`,

		{
			...DefaultLinkFields(),
			Source,
			Target,
			Relation,
			...Fields,
		},

		Slots,
	);

/** Build one canonical facet row. */
export const CreateFacet = (
	Subject: string,

	Facet: NoticeFacet,

	Name: string,

	Value: string,

	Fields: Partial<FacetRow> = {},

	Slots: ContainerSlots<FacetKind> = {},
): Facet =>
	CreateContainer<FacetKind>(
		`Facet:${Subject}:${Facet}`,

		{
			ID: `${Subject}/${Facet}`,
			Facet,
			Subject,
			Name,
			Value,
			Source: "",
			Provenance: "",
			Weight: ToContainerWeight(0),
			...Fields,
		},

		Slots,
	);

/** Build one typed placeholder hole (countable as 1 C, never a Link). */
export const CreatePlaceholder = (
	SlotName: string,

	Expected: string,

	Fields: Partial<PlaceholderFields> = {},

	Slots: ContainerSlots<PlaceholderKind> = {},
): Placeholder =>
	CreateContainer<PlaceholderKind>(
		`Placeholder:${SlotName}:${Expected}`,

		{
			Slot: SlotName,
			Expected,
			ExpectedContainer: "",
			State: PlaceholderState.Missing,
			Resolution: "",
			Fallback: "",
			Required: true,
			Cardinality: "One",
			Constraints: [],
			Origin: "",
			Provenance: "",
			...Fields,
		},

		Slots,
	);

/** Build one typed channel Container row. */
export const CreateChannel = (
	Fields: Partial<Channel> = {},

	Slots: ContainerSlots<ChannelSubject> = {},
): ChannelNotice => {
	const Body: Channel = { ...DefaultChannel(), ...Fields };

	return CreateContainer<ChannelSubject>(
		Body.ChannelID || `Channel:${Body.Route || Body.ChannelKind}`,

		Body,

		Slots,
	);
};

/** Typed registry view over Container rows keyed by NoticeID. */
export interface ContainerRegistry<Subject extends Kind = Kind> {
	readonly Rows: Map<NoticeID, Container<Subject>>;

	Insert(Row: Container<Subject>): void;

	Get(NoticeID: NoticeID): Container<Subject> | undefined;

	Has(NoticeID: NoticeID): boolean;

	Size(): number;

	Values(): readonly Container<Subject>[];

	Validate(): readonly string[];
}

/** Create the one typed Container registry view. */
export const CreateContainerRegistry = <
	Subject extends Kind = Kind,
>(): ContainerRegistry<Subject> => {
	const Rows = new Map<NoticeID, Container<Subject>>();

	return {
		Rows,

		Insert(Row) {
			Rows.set(Row.NoticeID, Row);
		},

		Get(NoticeID) {
			return Rows.get(NoticeID);
		},

		Has(NoticeID) {
			return Rows.has(NoticeID);
		},

		Size() {
			return Rows.size;
		},

		Values() {
			return [...Rows.values()];
		},

		Validate() {
			const Errors: string[] = [];

			for (const Row of Rows.values()) {
				for (const Error of ValidateContainer(Row).Errors)
					Errors.push(Error);
			}

			return Errors;
		},
	};
};

/** Mutable stratified graph view over Entities and Links. */
export interface MutableContainerGraph extends ContainerGraph {
	readonly Entities: Map<string, Entity>;

	readonly Links: Map<string, Link>;

	AddEntity(Entity: Entity): void;

	AddLink(Link: Link): readonly string[];

	Validate(): readonly string[];
}

const EntityIdentity = (Value: Entity): string | undefined =>
	typeof Value === "object" && Value !== null && "NoticeID" in Value
		? String((Value as { NoticeID: string }).NoticeID)
		: undefined;

/** Create the one stratified Container graph with derived Members/Children. */
export const CreateContainerGraph = (): MutableContainerGraph => {
	const Entities = new Map<string, Entity>();

	const Links = new Map<string, Link>();

	const Members = (ContainerID: string): readonly Entity[] => {
		const Seen = new Set<string>();

		const Found: Entity[] = [];

		const Add = (Identity: string | undefined): void => {
			if (Identity === undefined || Seen.has(Identity)) return;

			const Target = Entities.get(Identity);

			if (Target !== undefined) {
				Seen.add(Identity);

				Found.push(Target);
			}
		};

		for (const Link of Links.values()) {
			if (
				Link.Body.Relation === "Contains" &&
				Link.Body.Source === ContainerID
			)
				Add(Link.Body.Target);

			if (
				Link.Body.Relation === "PartOf" &&
				Link.Body.Target === ContainerID
			)
				Add(Link.Body.Source);
		}

		return Found;
	};

	const Graph: MutableContainerGraph = {
		Entities,

		Links,

		AddEntity(Value) {
			const Identity = EntityIdentity(Value);

			if (Identity !== undefined) Entities.set(Identity, Value);
		},

		AddLink(LinkValue) {
			const Errors: string[] = [];

			if (LinkValue.Body.Source === "")
				Errors.push("link source is empty");

			if (LinkValue.Body.Target === "")
				Errors.push("link target is empty");

			if (!Entities.has(LinkValue.Body.Source))
				Errors.push(
					`link source does not resolve: ${LinkValue.Body.Source}`,
				);

			if (!Entities.has(LinkValue.Body.Target))
				Errors.push(
					`link target does not resolve: ${LinkValue.Body.Target}`,
				);

			Links.set(LinkValue.NoticeID, LinkValue);

			return Errors;
		},

		Resolve(ContainerID) {
			return Entities.get(ContainerID);
		},

		Members,

		Children: Members,

		Closure(Relation, ContainerID) {
			const Seen = new Set<string>();

			const Found: Entity[] = [];

			const Queue: string[] = [ContainerID];

			while (Queue.length > 0) {
				const Current = Queue.shift() as string;

				for (const Link of Links.values()) {
					if (
						Link.Body.Relation !== Relation ||
						Link.Body.Source !== Current
					)
						continue;

					if (Seen.has(Link.Body.Target)) continue;

					Seen.add(Link.Body.Target);

					const Target = Entities.get(Link.Body.Target);

					if (Target !== undefined) {
						Found.push(Target);

						Queue.push(Link.Body.Target);
					}
				}
			}

			return Found;
		},

		Validate() {
			const Errors: string[] = [];

			for (const Link of Links.values()) {
				if (!Entities.has(Link.Body.Source))
					Errors.push(
						`link source does not resolve: ${Link.NoticeID} -> ${Link.Body.Source}`,
					);

				if (!Entities.has(Link.Body.Target))
					Errors.push(
						`link target does not resolve: ${Link.NoticeID} -> ${Link.Body.Target}`,
					);

				if (
					Link.Body.Relation === "Contains" ||
					Link.Body.Relation === "PartOf"
				) {
					const Seen = new Set<string>();

					const Visit = (Current: string): void => {
						if (Seen.has(Current)) {
							Errors.push(`containment cycle at ${Current}`);

							return;
						}

						Seen.add(Current);

						for (const Edge of Links.values()) {
							if (Edge.Body.Relation !== Link.Body.Relation)
								continue;

							if (Edge.Body.Source === Current)
								Visit(Edge.Body.Target);
						}
					};

					Visit(Link.Body.Source);
				}
			}

			return Errors;
		},
	};

	return Graph;
};

/** Validation outcome for one Container row. */
export interface ContainerValidation {
	readonly Valid: boolean;

	readonly Errors: readonly string[];
}

/** Validate identity, body, status and facet rows of one Container. */
export const ValidateContainer = (Row: Container): ContainerValidation => {
	const Errors: string[] = [];

	if (typeof Row.NoticeID !== "string" || Row.NoticeID.length === 0)
		Errors.push("NoticeID is empty");

	if (Row.Body === null || Row.Body === undefined)
		Errors.push("Body is missing");

	if (!NoticeStatus.All.includes(Row.Status as NoticeStatus))
		Errors.push(`unknown NoticeStatus: ${String(Row.Status)}`);

	const Facets = Row.Facets as unknown;

	if (Array.isArray(Facets) && Facets.length > 0)
		Errors.push("NoFacets must be empty");
	else if (Facets && typeof Facets === "object" && "Rows" in Facets) {
		const Rows = (Facets as Facets).Rows;

		for (const FacetRow of Rows.values()) {
			if (!NoticeFacet.All.includes(FacetRow.Body.Facet))
				Errors.push(
					`unknown NoticeFacet: ${String(FacetRow.Body.Facet)}`,
				);

			if (FacetRow.Body.Subject !== Row.NoticeID)
				Errors.push(`facet subject mismatch: ${FacetRow.NoticeID}`);
		}
	}

	return { Errors, Valid: Errors.length === 0 };
};

/** Describe one Container as `<Kind>:<NoticeID>`. */
export const DescribeContainer = (Row: Container): string => {
	const Name = (Row.Body as { Kind?: string } | null)?.Kind ?? "Container";

	return `${Name}:${Row.NoticeID}`;
};

/** Project the typed body row of one Container. */
export const ProjectContainer = <Subject extends Kind>(
	Row: Container<Subject>,
): Subject["Body"] => Row.Body;

/** Measure one Container row as 1 C plus its Measure slot weight. */
export const MeasureContainer = (Row: Container): ContainerMeasure => {
	const Measure = Row.Measure as ContainerMeasure | undefined;

	return CreateContainerMeasure(
		ToContainerCount(1),

		Measure?.Weight ?? ToContainerWeight(0),

		Measure?.Coverage,

		Measure?.Fulfillment,

		Measure?.SupportScore,

		Measure?.Disabled,
	);
};

/** Build the Universe root algebra; its Members exclude the Universe itself. */
export const CreateUniverse = (
	Parts: Omit<UniverseFields, "Members"> & {
		readonly Members?: readonly Entity[];
	},
): Universe => {
	const Body: UniverseFields = {
		...Parts,

		Members: (Parts.Members ?? []).filter(
			(Member) => EntityIdentity(Member) !== "Universe",
		),
	};

	return CreateContainer<UniverseKind>("Universe", Body);
};

/** Closed-enum predicates over canonical labels. */
export const IsRelationMarker = (Value: unknown): Value is RelationMarkerType =>
	typeof Value === "string" &&
	(RelationMarker.All as readonly string[]).includes(Value);

export const IsNoticeFacet = (Value: unknown): Value is NoticeFacet =>
	typeof Value === "string" &&
	(NoticeFacet.All as readonly string[]).includes(Value);

export const IsPlaceholderState = (
	Value: unknown,
): Value is PlaceholderStateType =>
	typeof Value === "string" &&
	(PlaceholderState.All as readonly string[]).includes(Value);

export const IsNoticeStatus = (Value: unknown): Value is NoticeStatus =>
	typeof Value === "string" &&
	(NoticeStatus.All as readonly string[]).includes(Value);

export {
	ChannelKind,
	NoticeFacet,
	NoticeStatus,
	PlaceholderState,
	RelationMarker,
} from "../Interface/Container.js";

export type {
	Atom,
	AtomKind as AtomKindName,
	AbilityFields,
	Carrier,
	Channel,
	ChannelKind as ChannelKindName,
	ChannelNotice,
	ChannelSubject,
	Container,
	ContainerCount,
	ContainerDelta,
	ContainerDimension,
	ContainerGraph,
	ContainerKind,
	ContainerMeasure,
	ContainerQuantity,
	ContainerRange,
	ContainerRatio,
	ContainerRef,
	ContainerWeight,
	ContextFields,
	Entity,
	EntityID,
	Facet,
	Facets,
	FacetKind,
	FacetRow,
	Kind,
	LayoutFields,
	Link,
	LinkFields,
	Nest,
	NoFacets,
	Notice,
	NoticeFacet as NoticeFacetName,
	NoticeID,
	NoticeStatus as NoticeStatusName,
	OriginFields,
	Placeholder,
	PlaceholderFields,
	PlaceholderKind,
	PlaceholderState as PlaceholderStateName,
	RelationMarker as RelationMarkerName,
	RelationSubject,
	Row,
	RuleFields,
	ShapeFields,
	StoreFields,
	Universe,
	UniverseFields,
	UniverseKind,
	ViewFields,
	WireFields,
};
