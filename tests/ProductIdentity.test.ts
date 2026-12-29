/**
 * # Common/tests/ProductIdentity.test.ts: generated product identity constants tests.
 *
 * @module Common/tests/ProductIdentity
 *
 * ## Contract
 *
 * - The scalar product identity constants live in `ProductIdentity/Constants.ts`;
 *   the main `ProductIdentity.ts` projection re-exports them and keeps
 *   `ProductConfiguration`.
 */

import { describe, expect, it } from "vitest";

import * as GeneratedProductIdentity from "../TypeScript/Generated/ProductIdentity.js";

import {
	ProductApplicationName,
	ProductDataFolderName,
	ProductNameLong,
	ProductURLProtocol,
} from "../TypeScript/Generated/ProductIdentity/Constants.js";

describe("ProductIdentity", () => {
	it("re-exports the compact constants module from the main projection", () => {
		expect(GeneratedProductIdentity.ProductApplicationName).toBe(
			ProductApplicationName,
		);

		expect(GeneratedProductIdentity.ProductDataFolderName).toBe(
			ProductDataFolderName,
		);

		expect(GeneratedProductIdentity.ProductNameLong).toBe(ProductNameLong);

		expect(GeneratedProductIdentity.ProductURLProtocol).toBe(
			ProductURLProtocol,
		);
	});

	it("keeps the full product configuration in the main projection", () => {
		expect(GeneratedProductIdentity.ProductConfiguration).toBeDefined();

		expect(GeneratedProductIdentity.ProductConfiguration.urlProtocol).toBe(
			ProductURLProtocol,
		);

		expect(GeneratedProductIdentity.ProductConfiguration.applicationName).toBe(
			ProductApplicationName,
		);
	});
});
