/**
 * # Common/TypeScript/Interface/Ontology/Classification: closed MetaType/TypeFamily/TypeCategory/TypeRole families.
 *
 * @module Interface/Ontology/Classification
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Classification: MetaType, TypeFamily and
 *   TypeCategory are closed typed families; classification is metadata/facets,
 *   never an inheritance tree and never a parallel row type.
 * - A type carries multiple families/roles/capabilities; TypeCategoryFamily maps
 *   every concrete category to its canonical family; MetaTypeFamily maps 1:1 by
 *   domain.
 * - Structure family types: Container, Collection, Group, Aggregate, Composite,
 *   Namespace, Repository, Registry, Environment, Scope, Context, Domain,
 *   Enclosure, Storage, Partition, BoundaryContainer.
 * - Information family types: Notice, Notification, Announcement, Alert, Warning,
 *   Advisory, Message, Bulletin, Declaration, Disclosure, Statement, Report,
 *   Reminder, Signal, InformationNotice, SystemNotice, StatusNotice, LegalNotice.
 */

/** Closed meta-type family: the top-level semantic domain of one type descriptor. */
export type MetaType =
	| "Entity"
	| "Process"
	| "State"
	| "Event"
	| "Relation"
	| "Property"
	| "Structure"
	| "Function"
	| "Constraint"
	| "Modality"
	| "Information"
	| "Semantic"
	| "Cognitive"
	| "Transformation"
	| "Emanation"
	| "Severance";

/** Closed MetaType labels in stable order. */
export const MetaType: {
	readonly Entity: "Entity";
	readonly Process: "Process";
	readonly State: "State";
	readonly Event: "Event";
	readonly Relation: "Relation";
	readonly Property: "Property";
	readonly Structure: "Structure";
	readonly Function: "Function";
	readonly Constraint: "Constraint";
	readonly Modality: "Modality";
	readonly Information: "Information";
	readonly Semantic: "Semantic";
	readonly Cognitive: "Cognitive";
	readonly Transformation: "Transformation";
	readonly Emanation: "Emanation";
	readonly Severance: "Severance";
	readonly All: readonly MetaType[];
} = {
	Entity: "Entity",
	Process: "Process",
	State: "State",
	Event: "Event",
	Relation: "Relation",
	Property: "Property",
	Structure: "Structure",
	Function: "Function",
	Constraint: "Constraint",
	Modality: "Modality",
	Information: "Information",
	Semantic: "Semantic",
	Cognitive: "Cognitive",
	Transformation: "Transformation",
	Emanation: "Emanation",
	Severance: "Severance",
	All: ["Entity", "Process", "State", "Event", "Relation", "Property", "Structure", "Function", "Constraint", "Modality", "Information", "Semantic", "Cognitive", "Transformation", "Emanation", "Severance"],
};

/** Canonical type family of one meta-type. */
export const MetaTypeFamily: Readonly<Record<MetaType, TypeFamily>> = {
	Entity: "Entity",
	Process: "Process",
	State: "State",
	Event: "Event",
	Relation: "Relation",
	Property: "Property",
	Structure: "Structure",
	Function: "Function",
	Constraint: "Constraint",
	Modality: "Modality",
	Information: "Information",
	Semantic: "Semantic",
	Cognitive: "Cognitive",
	Transformation: "Transformation",
	Emanation: "Emanation",
	Severance: "Severance",
};

/** Closed type family: the canonical grouping of a type descriptor. */
export type TypeFamily =
	| "Entity"
	| "Process"
	| "State"
	| "Event"
	| "Relation"
	| "Property"
	| "Structure"
	| "Function"
	| "Constraint"
	| "Modality"
	| "Information"
	| "Semantic"
	| "Cognitive"
	| "Transformation"
	| "Emanation"
	| "Severance";

/** Closed TypeFamily labels in stable order. */
export const TypeFamily: {
	readonly Entity: "Entity";
	readonly Process: "Process";
	readonly State: "State";
	readonly Event: "Event";
	readonly Relation: "Relation";
	readonly Property: "Property";
	readonly Structure: "Structure";
	readonly Function: "Function";
	readonly Constraint: "Constraint";
	readonly Modality: "Modality";
	readonly Information: "Information";
	readonly Semantic: "Semantic";
	readonly Cognitive: "Cognitive";
	readonly Transformation: "Transformation";
	readonly Emanation: "Emanation";
	readonly Severance: "Severance";
	readonly All: readonly TypeFamily[];
} = {
	Entity: "Entity",
	Process: "Process",
	State: "State",
	Event: "Event",
	Relation: "Relation",
	Property: "Property",
	Structure: "Structure",
	Function: "Function",
	Constraint: "Constraint",
	Modality: "Modality",
	Information: "Information",
	Semantic: "Semantic",
	Cognitive: "Cognitive",
	Transformation: "Transformation",
	Emanation: "Emanation",
	Severance: "Severance",
	All: ["Entity", "Process", "State", "Event", "Relation", "Property", "Structure", "Function", "Constraint", "Modality", "Information", "Semantic", "Cognitive", "Transformation", "Emanation", "Severance"],
};

/** Canonical meta-type of one type family. */
export const TypeFamilyMetaType: Readonly<Record<TypeFamily, MetaType>> = {
	Entity: "Entity",
	Process: "Process",
	State: "State",
	Event: "Event",
	Relation: "Relation",
	Property: "Property",
	Structure: "Structure",
	Function: "Function",
	Constraint: "Constraint",
	Modality: "Modality",
	Information: "Information",
	Semantic: "Semantic",
	Cognitive: "Cognitive",
	Transformation: "Transformation",
	Emanation: "Emanation",
	Severance: "Severance",
};

/** Closed type category: the concrete classification of one type descriptor. */
export type TypeCategory =
	| "Entity"
	| "Process"
	| "State"
	| "Event"
	| "Relation"
	| "Property"
	| "Structure"
	| "Function"
	| "Constraint"
	| "Modality"
	| "Information"
	| "Semantic"
	| "Cognitive"
	| "Transformation"
	| "Emanation"
	| "Severance"
	| "Container"
	| "Collection"
	| "Group"
	| "Aggregate"
	| "Composite"
	| "Namespace"
	| "Repository"
	| "Registry"
	| "Environment"
	| "Scope"
	| "Context"
	| "Domain"
	| "Enclosure"
	| "Storage"
	| "Partition"
	| "BoundaryContainer"
	| "Notice"
	| "Notification"
	| "Announcement"
	| "Alert"
	| "Warning"
	| "Advisory"
	| "Message"
	| "Bulletin"
	| "Declaration"
	| "Disclosure"
	| "Statement"
	| "Report"
	| "Reminder"
	| "Signal"
	| "InformationNotice"
	| "SystemNotice"
	| "StatusNotice"
	| "LegalNotice"
	| "Link"
	| "Facet"
	| "Channel"
	| "Placeholder"
	| "Atom"
	| "Field"
	| "Slot"
	| "Schema"
	| "Instance"
	| "Graph"
	| "Universal"
	| "System"
	| "SystemDescriptor"
	| "Realization"
	| "Projection"
	| "FixedPoint"
	| "Certificate"
	| "Evidence"
	| "Equivalence"
	| "Parity"
	| "Conformance";

/** Closed TypeCategory labels in stable order. */
export const TypeCategory: {
	readonly Entity: "Entity";
	readonly Process: "Process";
	readonly State: "State";
	readonly Event: "Event";
	readonly Relation: "Relation";
	readonly Property: "Property";
	readonly Structure: "Structure";
	readonly Function: "Function";
	readonly Constraint: "Constraint";
	readonly Modality: "Modality";
	readonly Information: "Information";
	readonly Semantic: "Semantic";
	readonly Cognitive: "Cognitive";
	readonly Transformation: "Transformation";
	readonly Emanation: "Emanation";
	readonly Severance: "Severance";
	readonly Container: "Container";
	readonly Collection: "Collection";
	readonly Group: "Group";
	readonly Aggregate: "Aggregate";
	readonly Composite: "Composite";
	readonly Namespace: "Namespace";
	readonly Repository: "Repository";
	readonly Registry: "Registry";
	readonly Environment: "Environment";
	readonly Scope: "Scope";
	readonly Context: "Context";
	readonly Domain: "Domain";
	readonly Enclosure: "Enclosure";
	readonly Storage: "Storage";
	readonly Partition: "Partition";
	readonly BoundaryContainer: "BoundaryContainer";
	readonly Notice: "Notice";
	readonly Notification: "Notification";
	readonly Announcement: "Announcement";
	readonly Alert: "Alert";
	readonly Warning: "Warning";
	readonly Advisory: "Advisory";
	readonly Message: "Message";
	readonly Bulletin: "Bulletin";
	readonly Declaration: "Declaration";
	readonly Disclosure: "Disclosure";
	readonly Statement: "Statement";
	readonly Report: "Report";
	readonly Reminder: "Reminder";
	readonly Signal: "Signal";
	readonly InformationNotice: "InformationNotice";
	readonly SystemNotice: "SystemNotice";
	readonly StatusNotice: "StatusNotice";
	readonly LegalNotice: "LegalNotice";
	readonly Link: "Link";
	readonly Facet: "Facet";
	readonly Channel: "Channel";
	readonly Placeholder: "Placeholder";
	readonly Atom: "Atom";
	readonly Field: "Field";
	readonly Slot: "Slot";
	readonly Schema: "Schema";
	readonly Instance: "Instance";
	readonly Graph: "Graph";
	readonly Universal: "Universal";
	readonly System: "System";
	readonly SystemDescriptor: "SystemDescriptor";
	readonly Realization: "Realization";
	readonly Projection: "Projection";
	readonly FixedPoint: "FixedPoint";
	readonly Certificate: "Certificate";
	readonly Evidence: "Evidence";
	readonly Equivalence: "Equivalence";
	readonly Parity: "Parity";
	readonly Conformance: "Conformance";
	readonly All: readonly TypeCategory[];
} = {
	Entity: "Entity",
	Process: "Process",
	State: "State",
	Event: "Event",
	Relation: "Relation",
	Property: "Property",
	Structure: "Structure",
	Function: "Function",
	Constraint: "Constraint",
	Modality: "Modality",
	Information: "Information",
	Semantic: "Semantic",
	Cognitive: "Cognitive",
	Transformation: "Transformation",
	Emanation: "Emanation",
	Severance: "Severance",
	Container: "Container",
	Collection: "Collection",
	Group: "Group",
	Aggregate: "Aggregate",
	Composite: "Composite",
	Namespace: "Namespace",
	Repository: "Repository",
	Registry: "Registry",
	Environment: "Environment",
	Scope: "Scope",
	Context: "Context",
	Domain: "Domain",
	Enclosure: "Enclosure",
	Storage: "Storage",
	Partition: "Partition",
	BoundaryContainer: "BoundaryContainer",
	Notice: "Notice",
	Notification: "Notification",
	Announcement: "Announcement",
	Alert: "Alert",
	Warning: "Warning",
	Advisory: "Advisory",
	Message: "Message",
	Bulletin: "Bulletin",
	Declaration: "Declaration",
	Disclosure: "Disclosure",
	Statement: "Statement",
	Report: "Report",
	Reminder: "Reminder",
	Signal: "Signal",
	InformationNotice: "InformationNotice",
	SystemNotice: "SystemNotice",
	StatusNotice: "StatusNotice",
	LegalNotice: "LegalNotice",
	Link: "Link",
	Facet: "Facet",
	Channel: "Channel",
	Placeholder: "Placeholder",
	Atom: "Atom",
	Field: "Field",
	Slot: "Slot",
	Schema: "Schema",
	Instance: "Instance",
	Graph: "Graph",
	Universal: "Universal",
	System: "System",
	SystemDescriptor: "SystemDescriptor",
	Realization: "Realization",
	Projection: "Projection",
	FixedPoint: "FixedPoint",
	Certificate: "Certificate",
	Evidence: "Evidence",
	Equivalence: "Equivalence",
	Parity: "Parity",
	Conformance: "Conformance",
	All: ["Entity", "Process", "State", "Event", "Relation", "Property", "Structure", "Function", "Constraint", "Modality", "Information", "Semantic", "Cognitive", "Transformation", "Emanation", "Severance", "Container", "Collection", "Group", "Aggregate", "Composite", "Namespace", "Repository", "Registry", "Environment", "Scope", "Context", "Domain", "Enclosure", "Storage", "Partition", "BoundaryContainer", "Notice", "Notification", "Announcement", "Alert", "Warning", "Advisory", "Message", "Bulletin", "Declaration", "Disclosure", "Statement", "Report", "Reminder", "Signal", "InformationNotice", "SystemNotice", "StatusNotice", "LegalNotice", "Link", "Facet", "Channel", "Placeholder", "Atom", "Field", "Slot", "Schema", "Instance", "Graph", "Universal", "System", "SystemDescriptor", "Realization", "Projection", "FixedPoint", "Certificate", "Evidence", "Equivalence", "Parity", "Conformance"],
};

/** Canonical family of one concrete type category. */
export const TypeCategoryFamily: Readonly<Record<TypeCategory, TypeFamily>> = {
	Entity: "Entity",
	Process: "Process",
	State: "State",
	Event: "Event",
	Relation: "Relation",
	Property: "Property",
	Structure: "Structure",
	Function: "Function",
	Constraint: "Constraint",
	Modality: "Modality",
	Information: "Information",
	Semantic: "Semantic",
	Cognitive: "Cognitive",
	Transformation: "Transformation",
	Emanation: "Emanation",
	Severance: "Severance",
	Container: "Structure",
	Collection: "Structure",
	Group: "Structure",
	Aggregate: "Structure",
	Composite: "Structure",
	Namespace: "Structure",
	Repository: "Structure",
	Registry: "Structure",
	Environment: "Structure",
	Scope: "Structure",
	Context: "Structure",
	Domain: "Structure",
	Enclosure: "Structure",
	Storage: "Structure",
	Partition: "Structure",
	BoundaryContainer: "Structure",
	Notice: "Information",
	Notification: "Information",
	Announcement: "Information",
	Alert: "Information",
	Warning: "Information",
	Advisory: "Information",
	Message: "Information",
	Bulletin: "Information",
	Declaration: "Information",
	Disclosure: "Information",
	Statement: "Information",
	Report: "Information",
	Reminder: "Information",
	Signal: "Information",
	InformationNotice: "Information",
	SystemNotice: "Information",
	StatusNotice: "Information",
	LegalNotice: "Information",
	Link: "Relation",
	Facet: "Structure",
	Channel: "Process",
	Placeholder: "Structure",
	Atom: "Entity",
	Field: "Property",
	Slot: "Property",
	Schema: "Structure",
	Instance: "Entity",
	Graph: "Structure",
	Universal: "Entity",
	System: "Structure",
	SystemDescriptor: "Structure",
	Realization: "Structure",
	Projection: "Structure",
	FixedPoint: "Structure",
	Certificate: "Information",
	Evidence: "Information",
	Equivalence: "Relation",
	Parity: "Relation",
	Conformance: "Relation",
};

/** Closed type role: what a type plays in the Container/Notice algebra. */
export type TypeRole =
	| "Container"
	| "Contained"
	| "Origin"
	| "Manifestation"
	| "Observer"
	| "Communicator"
	| "Recipient"
	| "Actor"
	| "Subject";

/** Closed TypeRole labels in stable order. */
export const TypeRole: {
	readonly Container: "Container";
	readonly Contained: "Contained";
	readonly Origin: "Origin";
	readonly Manifestation: "Manifestation";
	readonly Observer: "Observer";
	readonly Communicator: "Communicator";
	readonly Recipient: "Recipient";
	readonly Actor: "Actor";
	readonly Subject: "Subject";
	readonly All: readonly TypeRole[];
} = {
	Container: "Container",
	Contained: "Contained",
	Origin: "Origin",
	Manifestation: "Manifestation",
	Observer: "Observer",
	Communicator: "Communicator",
	Recipient: "Recipient",
	Actor: "Actor",
	Subject: "Subject",
	All: ["Container", "Contained", "Origin", "Manifestation", "Observer", "Communicator", "Recipient", "Actor", "Subject"],
};

/** Structure-family type names (role/capability labels, not inheritance). */
export const StructureFamilyTypes: readonly string[] = ["Container", "Collection", "Group", "Aggregate", "Composite", "Namespace", "Repository", "Registry", "Environment", "Scope", "Context", "Domain", "Enclosure", "Storage", "Partition", "BoundaryContainer"];

/** Information-family type names (role/capability labels, not inheritance). */
export const InformationFamilyTypes: readonly string[] = ["Notice", "Notification", "Announcement", "Alert", "Warning", "Advisory", "Message", "Bulletin", "Declaration", "Disclosure", "Statement", "Report", "Reminder", "Signal", "InformationNotice", "SystemNotice", "StatusNotice", "LegalNotice"];
