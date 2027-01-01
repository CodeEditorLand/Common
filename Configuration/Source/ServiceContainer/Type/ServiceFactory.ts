/**
 * # Common/Configuration/Source/ServiceContainer/Type/ServiceFactory.ts: synchronous service factory type.
 *
 * @module Common/Configuration/ServiceContainer/Type/ServiceFactory
 */

import type ServiceContainer from "../Interface/ServiceContainer.js";

/**
 * A factory resolves synchronously. An asynchronous service needs an explicit
 * initialisation step that the caller awaits, not a hidden promise inside
 * `get`.
 */
type TypeServiceFactory<T> = (container: ServiceContainer) => T;

export type { TypeServiceFactory as default };
