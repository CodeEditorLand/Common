//! # Route::Project: render the canonical route TypeScript projections
//!
//! ## Contract
//!
//! - `RoutePolicies() -> String`: renders Cocoon's
//!   `Element/Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts` as
//!   canonical `Container<RouteRowKind>` rows (`NoticeID + Body + Origin/Rule
//!   slots`, `RoutePolicyRows`, flat `RoutePolicies` codec map) from
//!   `Routes::Rows()`: the 52 numbered rows then the 35 named rows, each mapped
//!   from the closed `PolicyKind` to its policy module binding.
//! - `RouteCatalog() -> String`: renders Wind's
//!   `Element/Wind/Source/Configuration/RouteCatalog/Value/RouteCatalog.ts`
//!   as canonical `Container<RouteRowKind>` rows (`RouteCatalogRows`, flat
//!   `RouteCatalog` codec map) from the 50 numbered `Routes::Const` rows (the
//!   two `R24` variants are not catalog entries): `ID`, `Notes`, `Shape`,
//!   optional `Axes`, `Status` and `Title`, sorted by route identity.
//! - `RoutePresets() -> String`: renders Wind's
//!   `Element/Wind/Source/Configuration/Route/Value/RoutePresets.ts` as
//!   canonical `Container<RouteRowKind>` rows (`RoutePresetRows`, flat
//!   `RoutePresets` codec map) from `Routes::All_Presets()` (the 23
//!   `Presets::Const` rows plus the two `Extra_Presets`), sorted by preset
//!   name, with optional `Axes`.
//! - `Profiles() -> String`: renders Wind's
//!   `Element/Wind/Source/Configuration/Route/Value/Profiles.ts` as canonical
//!   `Container<RouteRowKind>` rows (`ProfileRows`, flat `Profiles` codec map)
//!   from `Profiles::Const` through `Routes::Preset_Shape`.
//! - `ProfileRoutes() -> String`: renders Wind's
//!   `Element/Wind/Source/Configuration/Route/Value/ProfileRoutes.ts` as
//!   canonical `Container<RouteRowKind>` rows (`ProfileRouteRows`, flat
//!   `ProfileRoutes` codec map) from `Profiles::Const` through
//!   `Routes::Representative_Of`.
//! - `Overlays() -> String`: renders Wind's overlay -> `Flavor` /
//!   `ProductFlavor` / `Tiers` delta projection as canonical
//!   `Container<RouteRowKind>` rows (`OverlayRows`, flat `Overlays` codec map)
//!   from `Overlays::Const`.
//! - `Dimension_TypeScript(Name) -> Option<String>`: renders one Wind route
//!   dimension value union from the closed route dimension enums (`Shell`,
//!   `Workbench`, `ExtensionHost`, `Transport` and `Compile`).
//! - `ProfilePresets() -> String`: renders Cocoon's
//!   `Element/Cocoon/Source/Configuration/Route/Value/ProfilePresets.ts` as
//!   canonical `Container<RouteRowKind>` rows (`ProfilePresetRows`, flat
//!   `ProfilePresets` codec map) from `Profiles::Const`: Body `Profile` and
//!   `Preset`.
//! - `CocoonOverlays() -> String`: renders Cocoon's
//!   `Element/Cocoon/Source/Configuration/Route/Value/Overlays.ts` as canonical
//!   `Container<RouteRowKind>` rows (`OverlayRows`, flat `Overlays` codec map)
//!   from `Overlays::Const`: Body `Name` and optional implied `Preset` (omitted
//!   for tier-only overlays).
//! - `MountainPresets() -> String`: renders Cocoon's
//!   `Element/Cocoon/Source/Configuration/Route/Value/MountainPresets.ts` as
//!   canonical `Container<RouteRowKind>` rows (`MountainPresetRows`, flat
//!   `MountainPresets` codec map) from the `Kind::Preset` rows of
//!   `Presets::Rows`, sorted by name: Body `Compile`, `ExtensionHost`, `Name`,
//!   `Shell`, `Transport` and `Workbench`.
//! - `MUST` derive every emitted row, policy, shape, axis, status, note,
//!   origin, NoticeID and slot from `Routes`, `Profiles` and `Overlays`; no
//!   second hand table.
//! - `MUST` emit deterministic bytes (pure `String` push order, no map
//!   iteration), the canonical `Container<RouteRowKind>` shape, LF line
//!   endings and escaping through `Quote`.
//!
//! ## Limits
//!
//! - Does not write files; the Maintain `CodegenRoute` generator writes them
//!   through the shared pre-render cache and `Hosted::File::WriteChanged`.
//! - Does not type-check TypeScript; Common's `tsc` does.

/// Escapes one TypeScript double-quoted string literal body.
fn Quote(Text: &str) -> String {
	let mut Out = String::new();

	for Character in Text.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Each => Out.push(Each),
		}
	}

	Out
}

/// Renders one TypeScript object key: bare when it is an identifier, quoted
/// otherwise.
fn Key(Name: &str) -> String {
	let Identifier = !Name.is_empty()
		&& Name
			.chars()
			.next()
			.map(|Each| Each.is_alphabetic() || Each == '_')
			.unwrap_or(false)
		&& Name
			.chars()
			.all(|Each| Each.is_alphanumeric() || Each == '_' || Each == '$');

	if Identifier { String::from(Name) } else { format!("\"{}\"", Quote(Name)) }
}

/// Renders the optional `Axes` object literal body; `None` when every axis is
/// at its default.
fn Axes_Literal(Axes: Routes::Axes) -> Option<String> {
	if Axes.Is_None() {
		return None;
	}

	let mut Parts: Vec<String> = Vec::new();

	if !Axes.Hosts.is_empty() {
		Parts.push(format!("Hosts: \"{}\"", Quote(Axes.Hosts)));
	}

	if !Axes.Windows.is_empty() {
		Parts.push(format!("Windows: \"{}\"", Quote(Axes.Windows)));
	}

	if !Axes.Workspace.is_empty() {
		Parts.push(format!("Workspace: \"{}\"", Quote(Axes.Workspace)));
	}

	if Axes.Offline {
		Parts.push(String::from("Offline: true"));
	}

	Some(Parts.join(", "))
}

/// Renders the canonical generated-file doc header.
fn Header(Path: &str, Summary: &str, Source: &str, Module: &str) -> String {
	format!(
		"/**\n * # {}: {}\n *\n * Generated by Maintain Codegen Route from `{}`; do not edit by hand.\n *\n * @module {}\n */\n\n",
		Path, Summary, Source, Module
	)
}

/// Renders the canonical `RouteOrigin` provenance constant.
fn Origin_Line(Source: &str) -> String {
	format!(
		"const RouteOrigin = {{ Certificate: \"\", Generator: \"Maintain Codegen Route\", Source: \"{}\", UpstreamDigest: \"\", UpstreamVersion: \"\" }} as const;\n\n",
		Quote(Source)
	)
}

/// Renders the shared `RouteRowKind` / `RouteRow` / `CreateRouteRow`
/// Container-row block.
fn Kind_Block() -> &'static str {
	"export interface RouteRowKind extends Kind {\n\treadonly Body: RouteRowBody;\n\treadonly Name: \"RouteRow\";\n\treadonly Facets: NoFacets;\n}\n\nexport type RouteRow = Container<RouteRowKind>;\n\nexport const CreateRouteRow = (NoticeID: NoticeID, Body: RouteRowBody, Slots: ContainerSlots<RouteRowKind> = {}): RouteRow => CreateContainer<RouteRowKind>(NoticeID, Body, Slots);\n\n"
}

/// Renders one TypeScript `Compile` string-literal array.
fn Compile_Array(Compile: &[&str]) -> String {
	let Values: Vec<String> = Compile
		.iter()
		.map(|Each| format!("\"{}\"", Quote(Each)))
		.collect();

	format!("[{}]", Values.join(", "))
}

/// Renders the canonical typed `Context` slot and `Origin` slot.
fn Context_Slot(Profile: &str, Scope: &str, Variant: &str) -> String {
	format!(
		"{{ Context: {{ Profile: \"{}\", Scope: \"{}\", Session: \"\", Variant: \"{}\", Window: \"\" }}, Origin: RouteOrigin }}",
		Quote(Profile),
		Quote(Scope),
		Quote(Variant),
	)
}

/// Maps one closed route policy to Cocoon's policy module binding.
fn Policy_Binding(Policy: Routes::PolicyKind::Enum) -> &'static str {
	match Policy {
		Routes::PolicyKind::Enum::Disabled => "DisabledPolicy",

		Routes::PolicyKind::Enum::Loopback => "LoopbackPolicy",

		Routes::PolicyKind::Enum::Bridge => "BridgePolicy",

		Routes::PolicyKind::Enum::Remote => "RemotePolicy",
	}
}

/// The unique policy module bindings used by `Routes::Rows()`, sorted.
fn Policy_Bindings() -> Vec<&'static str> {
	let mut Bindings: Vec<&'static str> = Vec::new();

	for (_, Policy) in Routes::Rows() {
		let Binding = Policy_Binding(Policy);

		if !Bindings.contains(&Binding) {
			Bindings.push(Binding);
		}
	}

	Bindings.sort_unstable();

	Bindings
}

/// The `PolicyRules` property key for one closed route policy.
fn Policy_Key(Policy: Routes::PolicyKind::Enum) -> String {
	let Binding = Policy_Binding(Policy);

	String::from(Binding.strip_suffix("Policy").unwrap_or(Binding))
}

/// Renders the `PolicyRules` slot table derived from the closed policy set.
fn Policy_Rules_Block() -> String {
	let mut Out = String::from("const PolicyRules = {\n");

	for Binding in Policy_Bindings() {
		let Name = Binding.strip_suffix("Policy").unwrap_or(Binding);

		let _ = write!(
			Out,
			"\t{}: {{ Capability: \"\", Effect: \"\", Guard: \"\", Policy: \"{}\", Reply: \"\", Tier: \"\" }},\n",
			Key(Name),
			Quote(Name)
		);
	}

	Out.push_str("} as const;\n\n");

	Out
}

/// Renders Cocoon's `RoutePolicies.ts` projection.
pub fn RoutePolicies() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	Out.push_str(&Header(
		"Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts",
		"every named route and its policy row.",
		Source,
		"Configuration/Route/Value/RoutePolicies",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("import type RelayPolicy from \"../Interface/RelayPolicy.js\";\n\n");

	for Binding in Policy_Bindings() {
		let _ = write!(Out, "import {} from \"./{}.js\";\n\n", Binding, Binding);
	}

	Out.push_str("/** Typed body of one route policy row: the flat wire key `Name` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody {\n\treadonly Name: string;\n\n\treadonly Policy: RelayPolicy;\n}\n\n");

	Out.push_str(Kind_Block());

	Out.push_str(&Origin_Line(Source));

	Out.push_str(&Policy_Rules_Block());

	Out.push_str("/** Canonical route policy rows: `RoutePolicy:<Name>` with the relay policy binding body. */\n");

	Out.push_str("export const RoutePolicyRows: readonly RouteRow[] = [\n");

	for (Name, Policy) in Routes::Rows() {
		if let Some(Row) = Routes::Find(Name) {
			let _ = write!(Out, "\t// {}: {}\n", Name, Row.Title);
		} else if let Some(Row) = Routes::Find_Named(Name) {
			if Row.Base.is_empty() {
				let _ = write!(Out, "\t// {}: route preset\n", Name);
			} else {
				let _ = write!(Out, "\t// {}: route alias -> {}\n", Name, Row.Base);
			}
		}

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"RoutePolicy:{}\", {{ Name: \"{}\", Policy: {} }}, {{ Origin: RouteOrigin, Rule: PolicyRules.{} }}),\n",
			Quote(Name),
			Quote(Name),
			Policy_Binding(Policy),
			Policy_Key(Policy)
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (route names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const RoutePolicies: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tRoutePolicyRows.map((Row): [string, RouteRow] => [Row.Body.Name, Row]),\n);\n\nexport default RoutePolicies;\n");

	Out
}

/// Renders Wind's `RouteCatalog.ts` projection.
pub fn RouteCatalog() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	let mut Rows: Vec<&Routes::Descriptor> =
		Routes::Const.iter().filter(|Each| !Each.ID.contains('-')).collect();

	Rows.sort_by_key(|Each| Each.ID);

	let Count = Rows.len();

	let Max = Rows
		.iter()
		.filter_map(|Each| Each.ID.strip_prefix('R'))
		.filter_map(|Rest| Rest.parse::<u32>().ok())
		.max()
		.unwrap_or(0);

	let Summary = format!("the R1-R{} route catalog mapped onto route shapes.", Max);

	Out.push_str(&Header(
		"Wind/Source/Configuration/RouteCatalog/Value/RouteCatalog.ts",
		&Summary,
		Source,
		"Configuration/RouteCatalog/Value/RouteCatalog",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("import type CatalogEntry from \"../Type/CatalogEntry.js\";\n\n");

	Out.push_str("/** Typed body of one route-catalog row: the flat wire key `ID` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody {\n\treadonly ID: string;\n\n\treadonly Notes: string;\n\n\treadonly Shape: CatalogEntry[\"Shape\"];\n\n\treadonly Axes?: CatalogEntry[\"Axes\"];\n\n\treadonly Status: CatalogEntry[\"Status\"];\n\n\treadonly Title: string;\n}\n\n");

	Out.push_str(Kind_Block());

	Out.push_str(&Origin_Line(Source));

	let _ = write!(
		Out,
		"/** Canonical route-catalog rows ({} numbered routes): `RouteCatalog:<ID>` with the catalog body. */\n",
		Count
	);

	Out.push_str("export const RouteCatalogRows: readonly RouteRow[] = [\n");

	for Row in Rows {
		let mut Body = String::new();

		if let Some(Literal) = Axes_Literal(Row.Axes) {
			let _ = write!(Body, "Axes: {{ {} }}, ", Literal);
		}

		let _ = write!(
			Body,
			"ID: \"{}\", Notes: \"{}\", Shape: {{ Compile: {}, ExtensionHost: \"{}\", Shell: \"{}\", Transport: \"{}\", Workbench: \"{}\" }}, Status: \"{}\", Title: \"{}\"",
			Quote(Row.ID),
			Quote(Row.Notes),
			Compile_Array(Row.Compile),
			Quote(Row.ExtensionHost),
			Quote(Row.Shell),
			Quote(Row.Transport),
			Quote(Row.Workbench),
			Quote(Row.Status),
			Quote(Row.Title)
		);

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"RouteCatalog:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
			Quote(Row.ID),
			Body
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (route ids) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const RouteCatalog: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tRouteCatalogRows.map((Row): [string, RouteRow] => [Row.Body.ID, Row]),\n);\n\nexport default RouteCatalog;\n");

	Out
}

/// Renders Wind's `RoutePresets.ts` projection.
pub fn RoutePresets() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	Out.push_str(&Header(
		"Wind/Source/Configuration/Route/Value/RoutePresets.ts",
		"named `LandRoute` presets and their route shape.",
		Source,
		"Configuration/Route/Value/RoutePresets",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("import type MappingRow from \"../Contract/MappingRow.js\";\n\n");

	Out.push_str("/** Typed body of one route preset row: the flat wire key `Name` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody extends MappingRow {\n\treadonly Name: string;\n}\n\n");

	Out.push_str(Kind_Block());

	Out.push_str(&Origin_Line(Source));

	Out.push_str("/** Canonical route preset rows: `RoutePreset:<Name>` with the preset shape body. */\n");

	Out.push_str("export const RoutePresetRows: readonly RouteRow[] = [\n");

	for Row in Routes::All_Presets() {
		let mut Body = String::new();

		if let Some(Literal) = Axes_Literal(Row.Axes) {
			let _ = write!(Body, "Axes: {{ {} }}, ", Literal);
		}

		let _ = write!(
			Body,
			"Compile: {}, ExtensionHost: \"{}\", Name: \"{}\", Shell: \"{}\", Transport: \"{}\", Workbench: \"{}\"",
			Compile_Array(Row.Compile.as_slice()),
			Quote(Row.ExtensionHost),
			Quote(Row.Name),
			Quote(Row.Shell),
			Quote(Row.Transport),
			Quote(Row.Workbench)
		);

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"RoutePreset:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
			Quote(Row.Name),
			Body
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (preset names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const RoutePresets: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tRoutePresetRows.map((Row): [string, RouteRow] => [Row.Body.Name, Row]),\n);\n\nexport default RoutePresets;\n");

	Out
}

/// Renders one Wind route-dimension TypeScript value union from the canonical
/// closed enum family (`Shell`, `Workbench`, `ExtensionHost`, `Transport`).
/// The Maintain `CodegenRoute` generator writes the result to Wind's
/// `Source/Configuration/Route/Dimension/<Name>Value.ts`.
pub fn Dimension_TypeScript(Name: &str) -> Option<String> {
	let (Label, Values): (&str, Vec<&'static str>) = match Name {
		"Shell" => {
			(
				"Shell dimension: who owns the window.",
				super::Dimension::Shell::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			)
		},

		"Workbench" => {
			(
				"Workbench dimension: how the UI is obtained.",
				super::Dimension::Workbench::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			)
		},

		"ExtensionHost" => {
			(
				"Extension-host dimension: where the extension host runs.",
				super::Dimension::ExtensionHost::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			)
		},

		"Transport" => {
			(
				"Renderer transport dimension.",
				super::Dimension::Transport::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			)
		},

 		"Compile" => {
 			(
 				"Compile dimension: which Rest flavour/compile output the route needs.",
 				super::Dimension::Compile::Enum::ALL
 					.iter()
 					.map(|Each| Each.As_Str())
 					.collect(),
 			)
 		},

		_ => return None,
	};

	let mut Out = String::new();

	let _ = writeln!(Out, "/** {Label} */\n");

	let _ = writeln!(Out, "type Type =");

	for (Index, Value) in Values.iter().enumerate() {
		let _ = writeln!(
			Out,
			"\t| \"{}\"{}",
			Value,
			match Index + 1 == Values.len() {
				true => ";",
				false => "",
			}
		);
	}

	let _ = write!(Out, "\nexport type {{ Type as default }};\n");

	Some(Out)
}

/// Renders Wind's `Profiles.ts` projection: every build profile mapped onto its
/// preset shape.
pub fn Profiles() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	Out.push_str(&Header(
		"Wind/Source/Configuration/Route/Value/Profiles.ts",
		"build profile -> route shape mapping.",
		Source,
		"Configuration/Route/Value/Profiles",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("import type MappingRow from \"../Contract/MappingRow.js\";\n\n");

	Out.push_str("/** Typed body of one route profile row: the flat wire key `Profile` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody extends MappingRow {\n\treadonly Profile: string;\n}\n\n");

	Out.push_str(Kind_Block());

	Out.push_str(&Origin_Line(Source));

	Out.push_str("/** Canonical route profile rows: `RouteProfile:<Profile>` with the profile shape body. */\n");

	Out.push_str("export const ProfileRows: readonly RouteRow[] = [\n");

	for (Profile, Preset) in super::Profiles::Const {
		if let Some(Shape) = Routes::Preset_Shape(Preset) {
			let mut Body = String::new();

			if let Some(Literal) = Axes_Literal(Shape.Axes) {
				let _ = write!(Body, "Axes: {{ {} }}, ", Literal);
			}

			let _ = write!(
				Body,
				"Compile: {}, ExtensionHost: \"{}\", Profile: \"{}\", Shell: \"{}\", Transport: \"{}\", Workbench: \"{}\"",
				Compile_Array(Shape.Compile.as_slice()),
				Quote(Shape.ExtensionHost),
				Quote(Profile),
				Quote(Shape.Shell),
				Quote(Shape.Transport),
				Quote(Shape.Workbench)
			);

			let _ = write!(
				Out,
				"\tCreateRouteRow(\"RouteProfile:{}\", {{ {} }}, {}),\n",
				Quote(Profile),
				Body,
				Context_Slot(Profile, "RouteProfile", "")
			);
		}
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (profile names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const Profiles: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tProfileRows.map((Row): [string, RouteRow] => [Row.Body.Profile, Row]),\n);\n\nexport default Profiles;\n");

	Out
}

/// Renders Wind's `ProfileRoutes.ts` projection: every build profile mapped
/// onto its representative route id.
pub fn ProfileRoutes() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	Out.push_str(&Header(
		"Wind/Source/Configuration/Route/Value/ProfileRoutes.ts",
		"route id each build profile resolves to.",
		Source,
		"Configuration/Route/Value/ProfileRoutes",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("/** Typed body of one profile route row: the flat wire key `Profile` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody {\n\treadonly Profile: string;\n\n\treadonly RouteID: string;\n}\n\n");

	Out.push_str(Kind_Block());

	Out.push_str(&Origin_Line(Source));

	Out.push_str("/** Canonical profile route rows: `ProfileRoute:<Profile>` mapped to its representative route id. */\n");

	Out.push_str("export const ProfileRouteRows: readonly RouteRow[] = [\n");

	for (Profile, Preset) in super::Profiles::Const {
		let Body = format!(
			"Profile: \"{}\", RouteID: \"{}\"",
			Quote(Profile),
			Quote(Routes::Representative_Of(Preset))
		);

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"ProfileRoute:{}\", {{ {} }}, {}),\n",
			Quote(Profile),
			Body,
			Context_Slot(Profile, "ProfileRoute", "")
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (profile names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const ProfileRoutes: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tProfileRouteRows.map((Row): [string, RouteRow] => [Row.Body.Profile, Row]),\n);\n\nexport default ProfileRoutes;\n");

	Out
}

/// Renders Wind's `Overlays.ts` projection: every `.env.Land.*` overlay mapped
/// onto its flavor/tier delta.
pub fn Overlays() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	Out.push_str(&Header(
		"Wind/Source/Configuration/Route/Value/Overlays.ts",
		"`.env.Land.*` overlays to flavor/tier deltas.",
		Source,
		"Configuration/Route/Value/Overlays",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("import type MappingRow from \"../Contract/MappingRow.js\";\n\n");

	Out.push_str("/** Typed body of one overlay row: the flat wire key `Name` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody extends MappingRow {\n\treadonly Name: string;\n}\n\n");

	Out.push_str(Kind_Block());

	Out.push_str(&Origin_Line(Source));

	Out.push_str("/** Canonical overlay rows: `RouteOverlay:<Name>` with the flavor/tier delta body. */\n");

	Out.push_str("export const OverlayRows: readonly RouteRow[] = [\n");

	for Row in super::Overlays::Const {
		let Flavor: Vec<String> = Row
			.Flavor
			.iter()
			.map(|Each| format!("\"{}\"", Quote(Each)))
			.collect();

		let mut Parts: Vec<String> = vec![
			format!("Flavor: [{}]", Flavor.join(", ")),
			format!("Name: \"{}\"", Quote(Row.Name)),
		];

		if !Row.ProductFlavor.is_empty() {
			Parts.push(format!("ProductFlavor: \"{}\"", Quote(Row.ProductFlavor)));
		}

		if !Row.Tiers.is_empty() {
			let Tiers: Vec<String> = Row
				.Tiers
				.iter()
				.map(|(Name, Value)| format!("{}: \"{}\"", Key(Name), Quote(Value)))
				.collect();

			Parts.push(format!("Tiers: {{ {} }}", Tiers.join(", ")));
		}

		let Body = Parts.join(", ");

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"RouteOverlay:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
			Quote(Row.Name),
			Body
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (overlay names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const Overlays: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tOverlayRows.map((Row): [string, RouteRow] => [Row.Body.Name, Row]),\n);\n\nexport default Overlays;\n");

	Out
}

/// Renders Cocoon's `ProfilePresets.ts` projection: every build profile mapped
/// onto its route preset.
pub fn ProfilePresets() -> String {
 	let Source = "Common::Domain::Route::Profiles";

 	let mut Out = String::new();

 	Out.push_str(&Header(
 		"Cocoon/Source/Configuration/Route/Value/ProfilePresets.ts",
 		"build profile to route preset mapping.",
 		Source,
 		"Configuration/Route/Value/ProfilePresets",
 	));

 	Out.push_str(crate::Generated::TS_Container_Import);

 	Out.push_str("/** Typed body of one profile preset row: the flat wire key `Profile` stays verbatim. */\n");

 	Out.push_str("export interface RouteRowBody {\n\treadonly Profile: string;\n\n\treadonly Preset: string;\n}\n\n");

 	Out.push_str(Kind_Block());

 	Out.push_str(&Origin_Line(Source));

 	Out.push_str("/** Canonical profile preset rows: `ProfilePreset:<Profile>` mapped to its route preset. */\n");

 	Out.push_str("export const ProfilePresetRows: readonly RouteRow[] = [\n");

 	for (Profile, Preset) in super::Profiles::Const {
 		let Body = format!(
 			"Profile: \"{}\", Preset: \"{}\"",
 			Quote(Profile),
 			Quote(Preset)
 		);

 		let _ = write!(
 			Out,
 			"\tCreateRouteRow(\"ProfilePreset:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
 			Quote(Profile),
 			Body
 		);
 	}

 	Out.push_str("];\n\n");

 	Out.push_str("/** Flat wire keys (profile names) mapped verbatim to canonical rows. */\n");

 	Out.push_str("export const ProfilePresets: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tProfilePresetRows.map((Row): [string, RouteRow] => [Row.Body.Profile, Row]),\n);\n\nexport default ProfilePresets;\n");

 	Out
}

/// Renders Cocoon's `Overlays.ts` projection: every `.env.Land.*` overlay and
/// its optional implied route preset.
pub fn CocoonOverlays() -> String {
 	let Source = "Common::Domain::Route::Overlays";

 	let mut Out = String::new();

 	Out.push_str(&Header(
 		"Cocoon/Source/Configuration/Route/Value/Overlays.ts",
 		"`.env.Land.*` overlays to implied route presets.",
 		Source,
 		"Configuration/Route/Value/Overlays",
 	));

 	Out.push_str(crate::Generated::TS_Container_Import);

 	Out.push_str("/** Typed body of one overlay preset row: the flat wire key `Name` stays verbatim. */\n");

 	Out.push_str("export interface RouteRowBody {\n\treadonly Name: string;\n\n\treadonly Preset?: string;\n}\n\n");

 	Out.push_str(Kind_Block());

 	Out.push_str(&Origin_Line(Source));

 	Out.push_str("/** Canonical overlay preset rows: `RouteOverlay:<Name>` with an optional implied preset. */\n");

 	Out.push_str("export const OverlayRows: readonly RouteRow[] = [\n");

 	for Row in super::Overlays::Const {
 		let Preset = match Row.Preset {
 			Some(Preset) => format!(", Preset: \"{}\"", Quote(Preset)),

 			None => String::new(),
 		};

 		let Body = format!("Name: \"{}\"{}", Quote(Row.Name), Preset);

 		let _ = write!(
 			Out,
 			"\tCreateRouteRow(\"RouteOverlay:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
 			Quote(Row.Name),
 			Body
 		);
 	}

 	Out.push_str("];\n\n");

 	Out.push_str("/** Flat wire keys (overlay names) mapped verbatim to canonical rows. */\n");

 	Out.push_str("export const Overlays: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tOverlayRows.map((Row): [string, RouteRow] => [Row.Body.Name, Row]),\n);\n\nexport default Overlays;\n");

 	Out
}

/// Renders Cocoon's `MountainPresets.ts` projection: the 23 canonical preset
/// rows with their dimensions and compile atoms.
pub fn MountainPresets() -> String {
 	let Source = "Common::Domain::Route::Presets";

 	let mut Rows: Vec<&super::Presets::Row> = super::Presets::Const
 		.iter()
 		.filter(|Each| matches!(Each.Kind, super::Presets::Kind::Preset))
 		.collect();

 	Rows.sort_by(|Left, Right| Left.Name.cmp(Right.Name));

 	let mut Out = String::new();

 	Out.push_str(&Header(
 		"Cocoon/Source/Configuration/Route/Value/MountainPresets.ts",
 		"the 23 canonical Mountain route preset rows.",
 		Source,
 		"Configuration/Route/Value/MountainPresets",
 	));

 	Out.push_str(crate::Generated::TS_Container_Import);

 	Out.push_str("/** Typed body of one Mountain preset row: the flat wire key `Name` stays verbatim. */\n");

 	Out.push_str("export interface RouteRowBody {\n\treadonly Compile: readonly string[];\n\n\treadonly ExtensionHost: string;\n\n\treadonly Name: string;\n\n\treadonly Shell: string;\n\n\treadonly Transport: string;\n\n\treadonly Workbench: string;\n}\n\n");

 	Out.push_str(Kind_Block());

 	Out.push_str(&Origin_Line(Source));

 	Out.push_str("/** Canonical Mountain preset rows: `MountainPreset:<Name>` with the preset dimensions. */\n");

 	Out.push_str("export const MountainPresetRows: readonly RouteRow[] = [\n");

 	for Row in Rows {
 		let Body = format!(
 			"Compile: {}, ExtensionHost: \"{}\", Name: \"{}\", Shell: \"{}\", Transport: \"{}\", Workbench: \"{}\"",
 			Compile_Array(Row.Compile),
 			Quote(Row.ExtensionHost),
 			Quote(Row.Name),
 			Quote(Row.Shell),
 			Quote(Row.Transport),
 			Quote(Row.Workbench)
 		);

 		let _ = write!(
 			Out,
 			"\tCreateRouteRow(\"MountainPreset:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
 			Quote(Row.Name),
 			Body
 		);
 	}

 	Out.push_str("];\n\n");

 	Out.push_str("/** Flat wire keys (preset names) mapped verbatim to canonical rows. */\n");

 	Out.push_str("export const MountainPresets: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tMountainPresetRows.map((Row): [string, RouteRow] => [Row.Body.Name, Row]),\n);\n\nexport default MountainPresets;\n");

 	Out
}

use std::fmt::Write as _;

use super::Routes;
