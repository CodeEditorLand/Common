/**
 * # Common/TypeScript/Function/Ontology: runtime constructors and validators for the Canonical Type Ontology layer.
 *
 * @module Function/Ontology
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology: CreateTypeDescriptor builds
 *   Container<TypeDescriptorKind> (TypeID = NoticeID) over CreateContainer;
 *   CreateTypeField/CreateSlotDescriptor/CreateTypeRelationRow build typed
 *   descriptor rows; CreateUniversalType builds the metadata view over a
 *   descriptor.
 * - CreateTypeRegistry builds the one Container<TypeRegistryKind> view keyed by
 *   TypeID; RegisterTypeDescriptor/GetTypeDescriptor/TypeRegistryGraph are its
 *   typed operations; CreateTypeGraph builds the one Container<TypeGraphKind>
 *   Notice/Link graph with TypeGraphOutgoing/Incoming derived indexes.
 * - Validation enforces the same laws as Rust Carrier::Ontology::Validation:
 *   classification consistency, non-empty roles/capabilities, unique parents/
 *   fields/slots, relation source/target integrity, resolved registry/graph
 *   targets and acyclic hierarchy/containment edges (L4).
 * - All rows reuse Function/Container.ts and Interface/Container.ts; no parallel
 *   ontology registry, table or root exists.
 *
 * ## Limits
 *
 * - Pure constructors and validation; no persistence, timers or transport.
 */

import {
	Capability,
	CertificateFamily,
	EvidenceFamily,
	MetaType,
	MetaTypeFamily,
	RealizationLanguage,
	RealizationPlane,
	Slot,
	TypeCategory,
	TypeCategoryFamily,
	TypeContainmentRelations,
	TypeFamily,
	TypeRole,
	type Certificate,
	type CertificateKind,
	type CertificateRow,
	type Conformance,
	type ConformanceCheck,
	type ConformanceCheckKind,
	type ConformanceKind,
	type ConformanceRow,
	type Equivalence,
	type EquivalenceKind,
	type EquivalenceRow,
	type Evidence,
	type EvidenceKind,
	type EvidenceRow,
	type ExactnessReport,
	type ExactnessReportKind,
	type ExactnessReportRow,
	type FixedPoint,
	type FixedPointKind,
	type FixedPointRow,
	type OntologyValidation,
	type Parity,
	type ParityKind,
	type ParityObligation,
	type ParityRow,
	type Projection,
	type Realization,
	type RealizationKind,
	type RealizationRow,
	type Realize,
	type RealizeKind,
	type RealizeRow,
	type RequiredContainer,
	type ScopeKind,
	type SelfSolutionRegister,
	type SelfSolutionRegisterKind,
	type SelfSolutionRegisterRow,
	type SlotDescriptor,
	type SolutionScope,
	type SolutionScopeRow,
	type Solve,
	type SolveKind,
	type SolveRow,
	type System,
	type SystemDescriptor,
	type SystemDescriptorKind,
	type SystemDescriptorRow,
	type SystemKind,
	type SystemRow,
	type TypeDescriptor,
	type TypeDescriptorKind,
	type TypeDescriptorRow,
	type TypeField,
	type TypeGraph,
	type TypeGraphKind,
	type TypeID,
	type TypeRegistry,
	type TypeRegistryKind,
	type TypeRelation,
	type TypeRelationRow,
	type UniversalType,
	type UniversalTypeKind,
	type VerifyFixedPoint,
	type VerifyFixedPointKind,
	type VerifyFixedPointRow,
} from "../Interface/Ontology.js";
import {
	CreateContainer,
	ToContainerCount,
	ToContainerWeight,
	ValidateContainer,
	type ContainerSlots,
	type Facets,
} from "./Container.js";

export {
	Capability,
	CapabilityProfile,
	CommunicationCapabilities,
	ContainerCapabilities,
	ContainerProfile,
	ContainerRoles,
	InformationFamilyTypes,
	MetaType,
	MetaTypeFamily,
	NoticeCapabilities,
	NoticeProfile,
	NoticeRoles,
	Slot,
	StructureCapabilities,
	StructureFamilyTypes,
	TypeCategory,
	TypeCategoryFamily,
	TypeFamily,
	TypeFamilyMetaType,
	TypeHierarchyRelations,
	TypeContainmentRelations,
	TypeRole,
	TypeRelation,
	TypeRelationInverse,
} from "../Interface/Ontology.js";

export type {
	CapabilityProfile as CapabilityProfileType,
	FamilyID,
	OntologyValidation,
	SlotDescriptor as SlotDescriptorType,
	TypeCategory as TypeCategoryName,
	TypeDescriptor,
	TypeDescriptorRow,
	TypeDescriptorKind,
	TypeFamily as TypeFamilyName,
	TypeField,
	TypeGraph,
	TypeGraphBody,
	TypeGraphKind,
	TypeID,
	TypeInstance,
	TypeInstanceID,
	TypeLink,
	TypeLinkRow,
	TypeRegistry,
	TypeRegistryBody,
	TypeRegistryKind,
	TypeRelationRow,
	TypeRole as TypeRoleName,
	TypeSchema,
	TypeSchemaRow,
	UniversalType,
	UniversalTypeRow,
	UniversalTypeKind,
} from "../Interface/Ontology.js";

/** Build one typed field descriptor. */
export const CreateTypeField = (
	Name: string,

	Type: TypeID,

	Fields: Partial<TypeField> = {},
): TypeField => ({
	Name,
	Type,
	Role: "Subject",
	Required: false,
	Cardinality: 0,
	Facet: "Metadata",
	...Fields,
});

/** Build one typed slot descriptor. */
export const CreateSlotDescriptor = (
	SlotValue: Slot,

	Type: TypeID,

	Fields: Partial<SlotDescriptor> = {},
): SlotDescriptor => ({
	Slot: SlotValue,
	Type,
	Required: false,
	Cardinality: 0,
	Facet: "Metadata",
	...Fields,
});

/** Build one typed descriptor-relation row. */
export const CreateTypeRelationRow = (
	Source: TypeID,

	Target: TypeID,

	Relation: TypeRelation,

	Fields: Partial<TypeRelationRow> = {},
): TypeRelationRow => ({
	Source,
	Target,
	Relation,
	Label: "",
	Role: "Subject",
	Cardinality: 0,
	Required: false,
	...Fields,
});

/** Build one TypeDescriptor Container row; TypeID is the row NoticeID and body TypeID. */
export const CreateTypeDescriptor = (
	TypeID: TypeID,

	Name: string,

	Family: TypeFamily,

	Category: TypeCategory,

	MetaTypeValue: MetaType,

	Fields: Partial<TypeDescriptorRow> = {},

	Slots: ContainerSlots<TypeDescriptorKind> = {},
): TypeDescriptor => {
	const Body: TypeDescriptorRow = {
		TypeID,

		Name,

		Family,

		Category,

		MetaType: MetaTypeValue,

		Roles: [],

		Capabilities: [],

		Parents: [],

		Aliases: [],

		Fields: [],

		Slots: [],

		Relations: [],

		Module: "",

		Source: "",
		...Fields,
	};

	const Facets = (Slots.Facets ?? { Rows: new Map() }) as Facets;

	return CreateContainer<TypeDescriptorKind>(TypeID, Body, {
		...Slots,
		Facets,
	});
};

/** Create the one typed TypeRegistry view over TypeDescriptor rows keyed by TypeID. */
export const CreateTypeRegistry = (
	Descriptors: readonly TypeDescriptor[] = [],

	RegistryID = "TypeRegistry",
): TypeRegistry => {
	const Rows = new Map<TypeID, TypeDescriptor>();

	for (const Descriptor of Descriptors) {
		Rows.set(Descriptor.Body.TypeID, Descriptor);
	}

	return CreateContainer<TypeRegistryKind>(RegistryID, {
		Descriptors: Rows,
		Name: RegistryID,
		RegistryID,
	});
};

/** Register or replace one descriptor keyed by its TypeID. */
export const RegisterTypeDescriptor = (
	Registry: TypeRegistry,

	Descriptor: TypeDescriptor,
): void => {
	const Rows = Registry.Body.Descriptors as Map<TypeID, TypeDescriptor>;

	Rows.set(Descriptor.Body.TypeID, Descriptor);
};

/** Look up one descriptor by TypeID. */
export const GetTypeDescriptor = (
	Registry: TypeRegistry,

	TypeID: TypeID,
): TypeDescriptor | undefined => Registry.Body.Descriptors.get(TypeID);

/** Project the typed Notice/Link graph over a registry. */
export const TypeRegistryGraph = (Registry: TypeRegistry): TypeGraph => {
	const Descriptors = [...Registry.Body.Descriptors.values()];

	const Relations = Descriptors.flatMap((Descriptor) => [
		...Descriptor.Body.Relations,
	]);

	return CreateContainer<TypeGraphKind>("TypeGraph", {
		Descriptors,
		Relations,
	});
};

/** Create the one typed TypeGraph over descriptors and TypeRelationRow edges. */
export const CreateTypeGraph = (
	Descriptors: readonly TypeDescriptor[] = [],

	Relations: readonly TypeRelationRow[] = [],
): TypeGraph =>
	CreateContainer<TypeGraphKind>("TypeGraph", { Descriptors, Relations });

/** Outgoing relation edges of one source TypeID. */
export const TypeGraphOutgoing = (
	Graph: TypeGraph,

	Source: TypeID,
): readonly TypeRelationRow[] =>
	Graph.Body.Relations.filter((Relation) => Relation.Source === Source);

/** Incoming relation edges of one target TypeID. */
export const TypeGraphIncoming = (
	Graph: TypeGraph,

	Target: TypeID,
): readonly TypeRelationRow[] =>
	Graph.Body.Relations.filter((Relation) => Relation.Target === Target);

/** Build one UniversalType metadata view over a descriptor. */
export const CreateUniversalType = (
	Descriptor: TypeDescriptor,

	Roles: readonly TypeRole[] = Descriptor.Body.Roles,

	Capabilities: readonly Capability[] = Descriptor.Body.Capabilities,

	Slots: ContainerSlots<UniversalTypeKind> = {},
): UniversalType =>
	CreateContainer<UniversalTypeKind>(
		Descriptor.Body.TypeID,

		{ Capabilities, Descriptor, Roles },

		{ ...Slots, Facets: (Slots.Facets ?? { Rows: new Map() }) as Facets },
	);

/** Validate that a category and meta-type belong to the declared family. */
export const ValidateClassification = (
	Family: TypeFamily,

	Category: TypeCategory,

	MetaTypeValue: MetaType,
): OntologyValidation => {
	const Errors: string[] = [];

	if (TypeCategoryFamily[Category] !== Family) {
		Errors.push(
			`type category ${Category} does not belong to family ${Family}`,
		);
	}

	if (MetaTypeFamily[MetaTypeValue] !== Family) {
		Errors.push(
			`type meta-type ${MetaTypeValue} does not belong to family ${Family}`,
		);
	}

	return { Errors, Valid: Errors.length === 0 };
};

/** Validate one typed field descriptor. */
export const ValidateTypeField = (Field: TypeField): OntologyValidation => {
	const Errors: string[] = [];

	if (Field.Name.length === 0)
		Errors.push("a type field needs a non-empty Name");

	if (Field.Type.length === 0)
		Errors.push(`type field ${Field.Name} needs a non-empty Type`);

	if (!TypeRole.All.includes(Field.Role))
		Errors.push(
			`type field ${Field.Name} has unknown Role ${String(Field.Role)}`,
		);

	return { Errors, Valid: Errors.length === 0 };
};

/** Validate one typed slot descriptor. */
export const ValidateSlotDescriptor = (
	SlotValue: SlotDescriptor,
): OntologyValidation => {
	const Errors: string[] = [];

	if (SlotValue.Type.length === 0)
		Errors.push(`slot ${SlotValue.Slot} needs a non-empty Type`);

	if (!Slot.All.includes(SlotValue.Slot))
		Errors.push(`unknown Slot ${String(SlotValue.Slot)}`);

	return { Errors, Valid: Errors.length === 0 };
};

/** Validate one typed relation row: non-empty Source/Target (L7), no self containment/hierarchy. */
export const ValidateTypeRelationRow = (
	Row: TypeRelationRow,
): OntologyValidation => {
	const Errors: string[] = [];

	if (Row.Source.length === 0)
		Errors.push("a type relation needs a non-empty Source");

	if (Row.Target.length === 0)
		Errors.push(
			"a type relation needs a non-empty Target (no null target, L7)",
		);

	if (
		Row.Source === Row.Target &&
		(TypeContainmentRelations.includes(Row.Relation) ||
			Row.Relation === "IsA" ||
			Row.Relation === "InstanceOf")
	) {
		Errors.push(
			`type relation ${Row.Relation} must not target its own source ${Row.Source}`,
		);
	}

	if (!TypeRole.All.includes(Row.Role))
		Errors.push(`type relation has unknown Role ${String(Row.Role)}`);

	return { Errors, Valid: Errors.length === 0 };
};

/** Shared acyclicity law over typed edges (DFS three-colour marking). */
export const IsAcyclic = (
	Edges: readonly (readonly [TypeID, TypeID])[],
): boolean => {
	const State = new Map<TypeID, number>();

	const Visit = (Node: TypeID): boolean => {
		const Mark = State.get(Node) ?? 0;

		if (Mark === 1) return false;

		if (Mark === 2) return true;

		State.set(Node, 1);

		for (const [From, To] of Edges) {
			if (From === Node && !Visit(To)) return false;
		}

		State.set(Node, 2);

		return true;
	};

	const Nodes = new Set<TypeID>();

	for (const [From, To] of Edges) {
		Nodes.add(From);

		Nodes.add(To);
	}

	for (const Node of Nodes) {
		if (!Visit(Node)) return false;
	}

	return true;
};

/** Validate one TypeDescriptor row: body, identity and typed facets. */
export const ValidateTypeDescriptor = (
	Descriptor: TypeDescriptor,
): OntologyValidation => {
	const Errors: string[] = [...ValidateContainer(Descriptor).Errors];

	const Body = Descriptor.Body;

	if (Body.TypeID.length === 0)
		Errors.push("a type descriptor needs a non-empty TypeID");

	if (Body.Name.length === 0)
		Errors.push(`type descriptor ${Body.TypeID} needs a non-empty Name`);

	Errors.push(
		...ValidateClassification(Body.Family, Body.Category, Body.MetaType)
			.Errors,
	);

	if (Body.Roles.length === 0)
		Errors.push(`type descriptor ${Body.TypeID} needs at least one role`);

	if (Body.Capabilities.length === 0)
		Errors.push(
			`type descriptor ${Body.TypeID} needs at least one capability`,
		);

	for (const Role of Body.Roles) {
		if (!TypeRole.All.includes(Role))
			Errors.push(`unknown TypeRole: ${String(Role)}`);
	}

	for (const CapabilityValue of Body.Capabilities) {
		if (!Capability.All.includes(CapabilityValue))
			Errors.push(`unknown Capability: ${String(CapabilityValue)}`);
	}

	if (Body.Parents.includes(Body.TypeID))
		Errors.push(
			`type descriptor ${Body.TypeID} must not be its own parent`,
		);

	if (new Set(Body.Parents).size !== Body.Parents.length)
		Errors.push(`type descriptor ${Body.TypeID} declares a parent twice`);

	const FieldNames = new Set<string>();

	for (const Field of Body.Fields) {
		Errors.push(...ValidateTypeField(Field).Errors);

		if (FieldNames.has(Field.Name))
			Errors.push(
				`type descriptor ${Body.TypeID} declares field ${Field.Name} twice`,
			);

		FieldNames.add(Field.Name);
	}

	const SlotNames = new Set<Slot>();

	for (const SlotValue of Body.Slots) {
		Errors.push(...ValidateSlotDescriptor(SlotValue).Errors);

		if (SlotNames.has(SlotValue.Slot))
			Errors.push(
				`type descriptor ${Body.TypeID} declares slot ${SlotValue.Slot} twice`,
			);

		SlotNames.add(SlotValue.Slot);
	}

	for (const Relation of Body.Relations) {
		Errors.push(...ValidateTypeRelationRow(Relation).Errors);

		if (Relation.Source !== Body.TypeID) {
			Errors.push(
				`type descriptor ${Body.TypeID} relation source ${Relation.Source} must equal the descriptor TypeID`,
			);
		}
	}

	if (Descriptor.NoticeID !== Body.TypeID) {
		Errors.push(
			`type descriptor ${Descriptor.NoticeID} identity differs from body TypeID ${Body.TypeID}`,
		);
	}

	return { Errors, Valid: Errors.length === 0 };
};

/** Validate one TypeRegistry view: every descriptor valid, resolved targets and acyclic edges. */
export const ValidateTypeRegistry = (
	Registry: TypeRegistry,
): OntologyValidation => {
	const Errors: string[] = [...ValidateContainer(Registry).Errors];

	const Body = Registry.Body;

	if (Body.RegistryID.length === 0)
		Errors.push("a type registry needs a non-empty RegistryID");

	const Edges: [TypeID, TypeID][] = [];

	for (const Descriptor of Body.Descriptors.values()) {
		Errors.push(...ValidateTypeDescriptor(Descriptor).Errors);

		for (const Parent of Descriptor.Body.Parents) {
			if (!Body.Descriptors.has(Parent)) {
				Errors.push(
					`type descriptor ${Descriptor.Body.TypeID} parent ${Parent} does not resolve`,
				);
			}

			Edges.push([Descriptor.Body.TypeID, Parent]);
		}

		for (const Relation of Descriptor.Body.Relations) {
			if (!Body.Descriptors.has(Relation.Target)) {
				Errors.push(
					`type descriptor ${Descriptor.Body.TypeID} relation target ${Relation.Target} does not resolve`,
				);
			}

			if (
				TypeContainmentRelations.includes(Relation.Relation) ||
				Relation.Relation === "IsA" ||
				Relation.Relation === "InstanceOf" ||
				Relation.Relation === "DerivedFrom"
			) {
				Edges.push([Relation.Source, Relation.Target]);
			}
		}
	}

	if (!IsAcyclic(Edges))
		Errors.push("type hierarchy/containment edges must be acyclic (L4)");

	return { Errors, Valid: Errors.length === 0 };
};

/** Validate one TypeGraph view: unique descriptor nodes, resolved edge endpoints and acyclic edges. */
export const ValidateTypeGraph = (Graph: TypeGraph): OntologyValidation => {
	const Errors: string[] = [...ValidateContainer(Graph).Errors];

	const Seen = new Set<TypeID>();

	for (const Descriptor of Graph.Body.Descriptors) {
		Errors.push(...ValidateTypeDescriptor(Descriptor).Errors);

		if (Seen.has(Descriptor.Body.TypeID)) {
			Errors.push(
				`type graph declares descriptor ${Descriptor.Body.TypeID} twice`,
			);
		}

		Seen.add(Descriptor.Body.TypeID);
	}

	const Edges: [TypeID, TypeID][] = [];

	for (const Relation of Graph.Body.Relations) {
		Errors.push(...ValidateTypeRelationRow(Relation).Errors);

		if (!Seen.has(Relation.Source))
			Errors.push(
				`type graph relation source ${Relation.Source} does not resolve`,
			);

		if (!Seen.has(Relation.Target))
			Errors.push(
				`type graph relation target ${Relation.Target} does not resolve`,
			);

		if (
			TypeContainmentRelations.includes(Relation.Relation) ||
			Relation.Relation === "IsA" ||
			Relation.Relation === "InstanceOf" ||
			Relation.Relation === "DerivedFrom"
		) {
			Edges.push([Relation.Source, Relation.Target]);
		}
	}

	if (!IsAcyclic(Edges))
		Errors.push(
			"type graph hierarchy/containment edges must be acyclic (L4)",
		);

	return { Errors, Valid: Errors.length === 0 };
};

/** Validate one UniversalType metadata view: valid descriptor, non-empty roles and capabilities. */
export const ValidateUniversalType = (
	View: UniversalType,
): OntologyValidation => {
	const Errors: string[] = [...ValidateContainer(View).Errors];

	if (View.Body.Descriptor === undefined)
		Errors.push("a universal type needs a descriptor");
	else Errors.push(...ValidateTypeDescriptor(View.Body.Descriptor).Errors);

	if (View.Body.Roles.length === 0)
		Errors.push("a universal type needs at least one role");

	if (View.Body.Capabilities.length === 0)
		Errors.push("a universal type needs at least one capability");

	return { Errors, Valid: Errors.length === 0 };
};

// --- SelfSolution rows (Carrier::Ontology::SelfSolution mirror) ---

/** Build one required Container row of an exactness scope. */
export const CreateRequiredContainer = (
	ContainerID: string,

	Name: string,

	Fields: Partial<RequiredContainer> = {},
): RequiredContainer => ({
	ContainerID,
	Name,
	Kind: "TypeDescriptor",
	Owner: "Substrate/Carrier",
	Plane: "LandRust",
	Status: "Implemented",
	Required: true,
	...Fields,
});

/** Build one canonical SolutionScope row (stratified MetaLevel 1 describes ObjectLevel 0). */
export const CreateSolutionScope = (
	ScopeID: string,

	Name: string,

	Required: readonly RequiredContainer[] = [],

	Fields: Partial<SolutionScopeRow> = {},
): SolutionScope =>
	CreateContainer<ScopeKind>(ScopeID, {
		ScopeID,
		Name,
		MetaLevel: 1,
		ObjectLevel: 0,
		AllowUnresolved: 0,
		Required,
		...Fields,
	});

/** Build one SystemDescriptor row over the canonical TypeRegistry. */
export const CreateSystemDescriptor = (
	DescriptorID: string,

	Name: string,

	ScopeID: string,

	Registry: TypeRegistry,

	Fields: Partial<SystemDescriptorRow> = {},
): SystemDescriptor =>
	CreateContainer<SystemDescriptorKind>(DescriptorID, {
		DescriptorID,
		Name,
		MetaLevel: 1,
		ObjectLevel: 0,
		ScopeID,
		Registry,
		Relations: [],
		RealizationIDs: [],
		ProjectionIDs: [],
		Digest: "",
		...Fields,
	});

/** Build one Realization row for a closed plane and language. */
export const CreateRealization = (
	RealizationID: string,

	Name: string,

	Plane: RealizationPlane,

	Language: RealizationLanguage,

	Owner: string,

	Root: string,

	DescriptorID: string,

	Fields: Partial<RealizationRow> = {},
): Realization =>
	CreateContainer<RealizationKind>(RealizationID, {
		RealizationID,
		Name,
		Plane,
		Language,
		Owner,
		Root,
		DescriptorID,
		Status: "Described",
		Canonical: [],
		ProjectionIDs: [],
		Digest: "",
		...Fields,
	});

/** Build one System root row. */
export const CreateSystem = (
	SystemID: string,

	Name: string,

	DescriptorID: string,

	ScopeID: string,

	Fields: Partial<SystemRow> = {},
): System =>
	CreateContainer<SystemKind>(SystemID, {
		SystemID,
		Name,
		MetaLevel: 1,
		ObjectLevel: 0,
		DescriptorID,
		ScopeID,
		Realizations: [],
		Projections: [],
		FixedPointID: "",
		CertificateIDs: [],
		ResidualGaps: [],
		...Fields,
	});

/** Build one Solve row over a descriptor projection plan. */
export const CreateSolve = (
	SolveID: string,

	DescriptorID: string,

	ScopeID: string,

	ProjectionIDs: readonly string[] = [],

	Fields: Partial<SolveRow> = {},
): Solve =>
	CreateContainer<SolveKind>(SolveID, {
		SolveID,
		DescriptorID,
		ScopeID,
		Required: ToContainerCount(ProjectionIDs.length),
		ProjectionIDs,
		Status: "Described",
		Digest: "",
		...Fields,
	});

/** Build one Realize row for a projection. */
export const CreateRealize = (
	RealizeID: string,

	ProjectionID: string,

	RealizationID: string,

	Target: string,

	Fields: Partial<RealizeRow> = {},
): Realize =>
	CreateContainer<RealizeKind>(RealizeID, {
		RealizeID,
		ProjectionID,
		RealizationID,
		Target,
		Digest: "",
		Idempotent: true,
		Status: "Described",
		...Fields,
	});

/** Build one fixed-point verification row. */
export const CreateVerifyFixedPoint = (
	VerifyID: string,

	SystemID: string,

	DescriptorID: string,

	DescriptorDigest: string,

	RealizedDigest: string,

	Fields: Partial<VerifyFixedPointRow> = {},
): VerifyFixedPoint =>
	CreateContainer<VerifyFixedPointKind>(VerifyID, {
		VerifyID,
		SystemID,
		DescriptorID,
		DescriptorDigest,
		RealizedDigest,
		Equivalent: DescriptorDigest === RealizedDigest,
		Holds: false,
		FixedPointID: "",
		CertificateID: "",
		Status: "Described",
		...Fields,
	});

/** Build one FixedPoint row. */
export const CreateFixedPoint = (
	FixedPointID: string,

	SystemID: string,

	DescriptorID: string,

	DescriptorDigest: string,

	RealizedDigest: string,

	Fields: Partial<FixedPointRow> = {},
): FixedPoint =>
	CreateContainer<FixedPointKind>(FixedPointID, {
		FixedPointID,
		SystemID,
		DescriptorID,
		DescriptorDigest,
		RealizedDigest,
		Equivalent: DescriptorDigest === RealizedDigest,
		Stable: false,
		Iterations: 1,
		EquivalenceID: "",
		CertificateID: "",
		ResidualGaps: ToContainerCount(0),
		Status: "Described",
		...Fields,
	});

/** Build one Equivalence row over EquivalentTo/MapsTo only. */
export const CreateEquivalence = (
	EquivalenceID: string,

	Left: string,

	Right: string,

	Fields: Partial<EquivalenceRow> = {},
): Equivalence =>
	CreateContainer<EquivalenceKind>(EquivalenceID, {
		EquivalenceID,
		Left,
		Right,
		Relation: "EquivalentTo",
		Holds: false,
		Witness: "",
		ScopeID: "Scope:Land",
		CertificateID: "",
		...Fields,
	});

/** Build one parity obligation row. */
export const CreateParityObligation = (
	ObligationID: string,

	Canonical: string,

	Left: string,

	Right: string,

	Fields: Partial<ParityObligation> = {},
): ParityObligation => ({
	ObligationID,
	Canonical,
	Left,
	Right,
	Relation: "EquivalentTo",
	Required: true,
	Holds: false,
	Witness: "",
	...Fields,
});

/** Build one Parity row with derived Passed/Total/Holds arithmetic. */
export const CreateParity = (
	ParityID: string,

	LeftRealization: string,

	RightRealization: string,

	ScopeID: string,

	Obligations: readonly ParityObligation[],

	Fields: Partial<ParityRow> = {},
): Parity => {
	const Total = Obligations.filter((Each) => Each.Required).length;

	const Passed = Obligations.filter(
		(Each) => Each.Required && Each.Holds,
	).length;

	return CreateContainer<ParityKind>(ParityID, {
		ParityID,
		LeftRealization,
		RightRealization,
		ScopeID,
		Obligations,
		Passed: ToContainerCount(Passed),
		Total: ToContainerCount(Total),
		Holds: Total > 0 && Passed === Total,
		CertificateID: "",
		...Fields,
	});
};

/** Build one typed conformance check row. */
export const CreateConformanceCheck = (
	CheckID: string,

	Kind: ConformanceCheckKind,

	Holds: boolean,

	Fields: Partial<ConformanceCheck> = {},
): ConformanceCheck => ({
	CheckID,
	Kind,
	Required: true,
	Holds,
	Witness: "",
	...Fields,
});

/** Build one Conformance row with derived Passed/Total/Holds arithmetic. */
export const CreateConformance = (
	ConformanceID: string,

	RealizationID: string,

	DescriptorID: string,

	ScopeID: string,

	Checks: readonly ConformanceCheck[],

	Fields: Partial<ConformanceRow> = {},
): Conformance => {
	const Total = Checks.filter((Each) => Each.Required).length;

	const Passed = Checks.filter((Each) => Each.Required && Each.Holds).length;

	return CreateContainer<ConformanceKind>(ConformanceID, {
		ConformanceID,
		RealizationID,
		DescriptorID,
		ScopeID,
		Checks,
		Passed: ToContainerCount(Passed),
		Total: ToContainerCount(Total),
		Holds: Total > 0 && Passed === Total,
		CertificateID: "",
		...Fields,
	});
};

/** Build one Certificate row; Holds requires non-empty Evidence and Provenance. */
export const CreateCertificate = (
	CertificateID: string,

	Kind: CertificateFamily,

	Subject: string,

	ScopeID: string,

	Fields: Partial<CertificateRow> = {},
): Certificate =>
	CreateContainer<CertificateKind>(CertificateID, {
		CertificateID,
		Kind,
		Subject,
		ScopeID,
		Digest: "",
		Holds: false,
		Issuer: "Carrier::Ontology::SelfSolution",
		Evidence: [],
		Provenance: "",
		...Fields,
	});

/** Build one Evidence row with a positive ContainerWeight. */
export const CreateEvidence = (
	EvidenceID: string,

	Family: EvidenceFamily,

	Subject: string,

	Reference: string,

	Fields: Partial<EvidenceRow> = {},
): Evidence =>
	CreateContainer<EvidenceKind>(EvidenceID, {
		EvidenceID,
		Family,
		Subject,
		Reference,
		Digest: "",
		Weight: ToContainerWeight(1),
		Valid: true,
		...Fields,
	});

/** Build the empty canonical SelfSolutionRegister view (BBTreeMap mirrors as typed Maps). */
export const CreateSelfSolutionRegister = (
	RegisterID = "SelfSolutionRegister:Land",

	Fields: Partial<SelfSolutionRegisterRow> = {},
): SelfSolutionRegister =>
	CreateContainer<SelfSolutionRegisterKind>(RegisterID, {
		RegisterID,
		SystemID: "",
		DescriptorID: "",
		ScopeID: "",
		Systems: new Map(),
		Descriptors: new Map(),
		Realizations: new Map(),
		Projections: new Map(),
		Solves: new Map(),
		Realizes: new Map(),
		FixedPoints: new Map(),
		VerifyFixedPoints: new Map(),
		Equivalences: new Map(),
		Parities: new Map(),
		Conformances: new Map(),
		Certificates: new Map(),
		Evidences: new Map(),
		Scopes: new Map(),
		ResidualGaps: [],
		...Fields,
	});

/** Register one Scope row into the SelfSolutionRegister keyed by NoticeID. */
export const RegisterSelfSolutionScope = (
	Register: SelfSolutionRegister,

	Row: SolutionScope,
): void => {
	(Register.Body.Scopes as Map<string, SolutionScope>).set(Row.NoticeID, Row);
};

/** Register one SystemDescriptor row into the SelfSolutionRegister keyed by NoticeID. */
export const RegisterSelfSolutionDescriptor = (
	Register: SelfSolutionRegister,

	Row: SystemDescriptor,
): void => {
	(Register.Body.Descriptors as Map<string, SystemDescriptor>).set(
		Row.NoticeID,

		Row,
	);
};

/** Register one Realization row into the SelfSolutionRegister keyed by NoticeID. */
export const RegisterSelfSolutionRealization = (
	Register: SelfSolutionRegister,

	Row: Realization,
): void => {
	(Register.Body.Realizations as Map<string, Realization>).set(
		Row.NoticeID,

		Row,
	);
};

/** Register one Projection row into the SelfSolutionRegister keyed by NoticeID. */
export const RegisterSelfSolutionProjection = (
	Register: SelfSolutionRegister,

	Row: Projection,
): void => {
	(Register.Body.Projections as Map<string, Projection>).set(
		Row.NoticeID,

		Row,
	);
};

/** Register one Certificate row into the SelfSolutionRegister keyed by NoticeID. */
export const RegisterSelfSolutionCertificate = (
	Register: SelfSolutionRegister,

	Row: Certificate,
): void => {
	(Register.Body.Certificates as Map<string, Certificate>).set(
		Row.NoticeID,

		Row,
	);
};

/** Register one Evidence row into the SelfSolutionRegister keyed by NoticeID. */
export const RegisterSelfSolutionEvidence = (
	Register: SelfSolutionRegister,

	Row: Evidence,
): void => {
	(Register.Body.Evidences as Map<string, Evidence>).set(Row.NoticeID, Row);
};

/** Build one ExactnessReport row. */
export const CreateExactnessReport = (
	ReportID: string,

	SystemID: string,

	ScopeID: string,

	Fields: Partial<ExactnessReportRow> = {},
): ExactnessReport =>
	CreateContainer<ExactnessReportKind>(ReportID, {
		ReportID,
		SystemID,
		ScopeID,
		Required: ToContainerCount(0),
		Covered: ToContainerCount(0),
		Fulfilled: ToContainerCount(0),
		Missing: ToContainerCount(0),
		Stub: ToContainerCount(0),
		FallbackOnly: ToContainerCount(0),
		ResidualGaps: ToContainerCount(0),
		FixedPointHolds: false,
		ParityHolds: false,
		ConformanceHolds: false,
		CertificateHolds: false,
		Exact: false,
		...Fields,
	});
