/**
 * # Common/Configuration/Source/ServiceContainer/Interface/Layer.ts: token, factory, and declared dependencies Container row.
 *
 * @module Common/Configuration/ServiceContainer/Interface/Layer
 */

import { CreateContainer } from "@codeeditorland/common/Target/Function/Container.js";

import type {
	Container,
	Kind,
	NoFacets,
} from "@codeeditorland/common/Target/Function/Container.js";

import type ServiceFactory from "../Type/ServiceFactory.js";

import type ServiceToken from "../Type/ServiceToken.js";

/** Typed body of one token/factory/dependency layer Container row. */
export interface ServiceLayerBody<T> {
	readonly token: ServiceToken<T>;

	readonly factory: ServiceFactory<T>;

	readonly deps: readonly ServiceToken<unknown>[];
}

export interface ServiceLayerKind<T> extends Kind {
	readonly Body: ServiceLayerBody<T>;

	readonly Name: "ServiceLayer";

	readonly Facets: NoFacets;
}

/** One token, factory, and declared dependencies Container row; the container does not consume it itself. */
type Type<T> = Container<ServiceLayerKind<T>>;

/** Build one token/factory/dependency layer Container row. */
export const CreateServiceLayerRow = <T>(Body: ServiceLayerBody<T>): Type<T> =>
	CreateContainer<ServiceLayerKind<T>>(`ServiceLayer:${String(Body.token)}`, Body);

export type { Type as default };
