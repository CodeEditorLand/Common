/**
 * # Common/Configuration/Source/ServiceContainer/Type/Entry.ts: one registered service entry Container row.
 *
 * @module Common/Configuration/ServiceContainer/Type/Entry
 */

import { CreateContainer } from "@codeeditorland/common/Target/Function/Container.js";

import type {
	Container,
	Kind,
	NoFacets,
} from "@codeeditorland/common/Target/Function/Container.js";

import type ServiceFactory from "./ServiceFactory.js";

import type ServiceToken from "./ServiceToken.js";

/** Typed body of one registered service entry Container row. */
export interface ServiceEntryBody {
	readonly factory: ServiceFactory<unknown>;

	readonly deps: readonly ServiceToken<unknown>[];
}

export interface ServiceEntryKind extends Kind {
	readonly Body: ServiceEntryBody;

	readonly Name: "ServiceEntry";

	readonly Facets: NoFacets;
}

/** One registered service entry Container row. */
type TypeEntryType = Container<ServiceEntryKind>;

/** Build one registered service entry Container row. */
export const CreateServiceEntry = (Body: ServiceEntryBody): TypeEntryType =>
	CreateContainer<ServiceEntryKind>(
		`ServiceEntry:${String(Body.factory)}`,

		Body,
	);

export type { TypeEntryType as default };
