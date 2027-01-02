//! # Surface::TypeShape::Description: framework self-description rows and catalog
//!
//! ## Contract
//!
//! - `ShapeDescriptionKind::Enum` is the closed declaration kind (`Struct`,
//!   `Enum`, `Trait`, `Function`, `Module`, `Alias`, `Constant`, `Field`,
//!   `Variant`).
//! - `ShapeDescription` is one framework declaration row;
//!   `ShapeDescriptionMember` is one typed member; `To_Notice` projects onto
//!   the canonical `Notice<TypeShapeKind>` row
//!   (`Surface::TypeShape::TypeShape`).
//! - `CoreType::Enum` is the closed set of core framework types the catalog
//!   must describe; `DescriptionCatalog` owns the rows and
//!   `Validate`/`Coverage`/
//!   `Describe`/`Measure`/`Gaps`/`Render_Rust`/`Render_Ts`/`To_Notices`.
//! - `Describe` rows validate through `Surface::Validate::Rows`, conform
//!   through `Surface::Validate::Conform::Rows` and close with zero
//!   `Surface::Gap` gaps.
//!
//! ## Limits
//!
//! - Declaration model only; the catalog rows are derived from the framework's
//!   own source by `DeriveTransport::Transport::Project::TypeShape` (Maintain).

// Closed declaration kind of one framework type shape.
Carrier::Define_Closed_Module!(
	ShapeDescriptionKind,
	Struct,
	Enum,
	Trait,
	Function,
	Module,
	Alias,
	Constant,
	Field,
	Variant
);

/// The rich recursive type reference is owned by the parent TypeShape module.
pub type TypeRef = super::TypeRef;

/// One typed member (field, variant, associated item) of a `ShapeDescription`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ShapeDescriptionMember {
	pub Name: String,

	pub Kind: ShapeDescriptionKind::Enum,

	pub Type: String,

	pub Optional: bool,
}

/// One framework declaration shape (a self-description row).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ShapeDescription {
	pub ID: String,

	pub Name: String,

	pub Module: String,

	pub Kind: ShapeDescriptionKind::Enum,

	pub Members: Vec<ShapeDescriptionMember>,

	pub Source: String,

	pub Provenance: String,
}

impl ShapeDescription {
	/// Canonical address `TypeShape:<Module>.<Name>`.
	pub fn Key(&self) -> String {
		format!("TypeShape:{}.{}", self.Module, self.Name)
	}

	/// Canonical typed signature (`Kind<Member:Type,...>`).
	pub fn TypeSignature(&self) -> String {
		let Members: Vec<String> = self
			.Members
			.iter()
			.map(|Each| format!("{}:{}", Each.Name, Each.Type))
			.collect();

		format!("{}<{}>", self.Kind.As_Str(), Members.join(","))
	}

	/// Projects this self-description row onto the canonical
	/// `Notice<TypeShapeKind>` row.
	pub fn To_Notice(&self) -> crate::Notice::TypeShape {
		let ID = self.ID.clone();

		let Body = super::Struct {
			ID: ID.clone(),

			Kind: self.Kind.As_Str().to_string(),

			TypeSignature: self.TypeSignature(),

			Owner: String::from("Common"),

			Provenance: self.Provenance.clone(),

			Weight: 1,

			Name: self.Name.clone(),

			Declaration: Self::Declaration_Of(self.Kind),

			Signature: super::TypeSignature {
				Text: self.TypeSignature(),
				..super::TypeSignature::default()
			},

			Members: self.Members.iter().map(|Each| Each.To_Rich()).collect(),

			Namespace: self.Module.clone(),

			Source: self.Source.clone(),
			..super::Struct::default()
		};

		crate::Notice::TypeShape::From_Body(ID, Body)
	}

	fn Declaration_Of(
		Kind: ShapeDescriptionKind::Enum,
	) -> super::DeclarationKind::Enum {
		use super::DeclarationKind::Enum as Rich;

		match Kind {
			ShapeDescriptionKind::Enum::Struct => Rich::Class,

			ShapeDescriptionKind::Enum::Enum => Rich::Enum,

			ShapeDescriptionKind::Enum::Trait => Rich::Interface,

			ShapeDescriptionKind::Enum::Function => Rich::Function,

			ShapeDescriptionKind::Enum::Module => Rich::Namespace,

			ShapeDescriptionKind::Enum::Alias => Rich::Alias,

			ShapeDescriptionKind::Enum::Constant => Rich::Const,

			ShapeDescriptionKind::Enum::Field => Rich::Variable,

			ShapeDescriptionKind::Enum::Variant => Rich::Enum,
		}
	}
}

impl ShapeDescriptionMember {
	/// Projects this self-description member onto the rich `TypeMember` owner.
	pub fn To_Rich(&self) -> super::TypeMember {
		use super::{MemberKind, Optionality};

		let Kind = match self.Kind {
			ShapeDescriptionKind::Enum::Function => MemberKind::Enum::Method,

			ShapeDescriptionKind::Enum::Variant => MemberKind::Enum::EnumMember,

			_ => MemberKind::Enum::Property,
		};

		let Modifier = match self.Optional {
			true => Optionality::Enum::Optional,

			false => Optionality::Enum::Required,
		};

		super::TypeMember {
			Name: self.Name.clone(),

			Kind,

			Type: super::Parse::Type_Ref(&self.Type),

			Optionality: Modifier,
		}
	}
}

impl From<&ShapeDescription> for crate::Notice::TypeShape {
	fn from(Value: &ShapeDescription) -> Self { Value.To_Notice() }
}

impl From<ShapeDescription> for crate::Notice::TypeShape {
	fn from(Value: ShapeDescription) -> Self { Value.To_Notice() }
}

// Closed set of core framework types the self-description catalog must cover.
Carrier::Define_Closed_Module!(
	CoreType,
	SurfaceDescriptor,
	Surface,
	Bridge,
	Node,
	Edge,
	Graph,
	Kind,
	Relation,
	TypeShape,
	TypeRef,
	OwnerGate,
	Codec,
	Router,
	Scope,
	EffectLedger,
	Provenance,
	Gate,
	Measurement,
	VerifiedContractUnit
);

impl CoreType::Enum {
	/// Source symbols that satisfy this core type (aliases included).
	pub const fn Symbols(self) -> &'static [&'static str] {
		match self {
			Self::SurfaceDescriptor => &["SurfaceDescriptor"],

			Self::Surface => &["Surface"],

			Self::Bridge => &["Bridge"],

			Self::Node => &["Node"],

			Self::Edge => &["Edge"],

			Self::Graph => &["Graph"],

			Self::Kind => &["Kind"],

			Self::Relation => &["Relation"],

			Self::TypeShape => &["TypeShape"],

			Self::TypeRef => &["TypeRef"],

			Self::OwnerGate => &["OwnerGate"],

			Self::Codec => &["Codec"],

			Self::Router => &["Router"],

			Self::Scope => &["Scope"],

			Self::EffectLedger => &["EffectLedger"],

			Self::Provenance => &["Provenance"],

			Self::Gate => &["Gate"],

			Self::Measurement => &["Measurement", "SurfaceMeasurement"],

			Self::VerifiedContractUnit => &["VerifiedContractUnit"],
		}
	}
}

/// Visitor over derived self-description rows.
pub trait Visitor {
	fn Visit(&self, Shape: &ShapeDescription);
}

/// Catalog of framework self-description rows (ALL/COUNT/visitor source);
/// `To_Notices` projects every row to the canonical `Notice<TypeShapeKind>`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DescriptionCatalog {
	pub Rows: Vec<ShapeDescription>,
}

impl DescriptionCatalog {
	/// Builds a catalog from derived rows.
	pub fn New(Rows: Vec<ShapeDescription>) -> Self { Self { Rows } }

	/// Number of shapes in the catalog.
	pub fn Count(&self) -> usize { self.Rows.len() }

	/// Visits every shape in catalog order.
	pub fn Visit<V: Visitor>(&self, Visitor: &V) {
		for Shape in &self.Rows {
			Visitor.Visit(Shape);
		}
	}

	/// Finds the first shape carrying `Symbol` as its name.
	pub fn Find(&self, Symbol: &str) -> Option<&ShapeDescription> {
		self.Rows.iter().find(|Each| Each.Name == Symbol)
	}

	/// Validates canonical ids, kinds, member kinds and uniqueness.
	pub fn Validate(&self) -> Result<(), String> {
		let mut Seen = std::collections::BTreeSet::new();

		for Shape in &self.Rows {
			for (Name, Value) in [
				("Name", &Shape.Name),
				("Module", &Shape.Module),
				("Source", &Shape.Source),
				("Provenance", &Shape.Provenance),
			] {
				if Value.trim().is_empty() {
					return Err(format!(
						"type-shape `{}`: {Name} must not be empty",
						Shape.ID
					));
				}
			}

			let Expected = Shape.Key();

			if Shape.ID != Expected {
				return Err(format!(
					"type-shape `{}`: id must be the canonical address `{Expected}`",
					Shape.ID
				));
			}

			if !Seen.insert(Shape.ID.clone()) {
				return Err(format!("type-shape `{}` is duplicated", Shape.ID));
			}

			for Member in &Shape.Members {
				if Member.Name.trim().is_empty() {
					return Err(format!(
						"type-shape `{}`: member name must not be empty",
						Shape.ID
					));
				}

				let Valid = match Shape.Kind {
					ShapeDescriptionKind::Enum::Struct => {
						Member.Kind == ShapeDescriptionKind::Enum::Field
					},

					ShapeDescriptionKind::Enum::Enum => {
						Member.Kind == ShapeDescriptionKind::Enum::Variant
					},

					ShapeDescriptionKind::Enum::Trait => {
						matches!(
							Member.Kind,
							ShapeDescriptionKind::Enum::Function
								| ShapeDescriptionKind::Enum::Alias
								| ShapeDescriptionKind::Enum::Constant
						)
					},

					_ => false,
				};

				if !Valid {
					return Err(format!(
						"type-shape `{}`: member `{}` kind `{}` is invalid for shape kind `{}`",
						Shape.ID,
						Member.Name,
						Member.Kind.As_Str(),
						Shape.Kind.As_Str()
					));
				}
			}
		}

		Ok(())
	}

	/// Requires every `CoreType` to be described by at least one shape symbol.
	pub fn Coverage(&self) -> Result<(), String> {
		for Core in CoreType::Enum::ALL {
			let Present =
				Core.Symbols().iter().any(|Symbol| self.Find(Symbol).is_some());

			if !Present {
				return Err(format!(
					"type-shape coverage: missing core framework type `{}` (expected one of {:?})",
					Core.As_Str(),
					Core.Symbols()
				));
			}
		}

		Ok(())
	}

	/// Projects one `SurfaceDescriptor` row per shape
	/// (BuildDerivation/Derivation).
	pub fn Describe(&self) -> Vec<crate::Surface::Descriptor::Struct> {
		let mut Out = Vec::new();

		for Shape in &self.Rows {
			let Member = format!("{}.{}", Shape.Module, Shape.Name);

			let ID = crate::Surface::Validate::Key(
				crate::Surface::Kind::Enum::BuildDerivation,
				"TypeShape",
				&Member,
			);

			Out.push(crate::Surface::Descriptor::Struct {
				ID,
				Kind: crate::Surface::Kind::Enum::BuildDerivation,
				Pattern: crate::Surface::Pattern::Enum::Derivation,
				Shape: "TypeShape".to_string(),
				Member,
				TypeSignature: Shape.TypeSignature(),
				Direction: "Local".to_string(),
				Request: String::new(),
				Response: String::new(),
				Event: String::new(),
				Stream: String::new(),
				Handle: String::new(),
				Key: Shape.Key(),
				Codec: "None".to_string(),
				Owner: "Common".to_string(),
				ReplyPolicy: "None".to_string(),
				EffectPolicy: "None".to_string(),
				Guard: "None".to_string(),
				SessionScope: "Stateless".to_string(),
				Capability: "Surface".to_string(),
				Tier: "Common".to_string(),
				Provenance: Shape.Provenance.clone(),
				Certificate: "Maintain.Validate.SurfaceSelfDescribe"
					.to_string(),
				Tests: "Element/Common/Configuration/Source/Surface/Test.rs"
					.to_string(),
				Family: "SurfaceSelf".to_string(),
				Source: Shape.Source.clone(),
				State: crate::Surface::State::Lifecycle::Enum::Verified,
				Implementation:
					crate::Surface::State::Implementation::Enum::Native,
				Verification: crate::Surface::State::Verification::Enum::Static,
				Weight: 1,
				Tile: String::new(),
				Match: "Exact".to_string(),
				Provider: "Native".to_string(),
				RowState: "ProductTile".to_string(),
			});
		}

		Out
	}

	/// Weighted measurement over the described rows.
	pub fn Measure(&self) -> crate::Surface::Measurement::Struct {
		crate::Surface::Measurement::Struct::Count(&self.Describe())
	}

	/// Open closure gaps over the described rows (expected empty for a closed
	/// catalog).
	pub fn Gaps(&self) -> Vec<crate::Surface::Gap::Row> {
		crate::Surface::Gap::Collect(&self.Describe())
	}

	/// Emits the typed Rust catalog projection (`ALL`/`COUNT`/`Rows`/`Visit`).
	pub fn Render_Rust(&self) -> String {
		let mut Out = String::from(
			"// Generated by Maintain DeriveTransport::Transport::Project::TypeShape; do not edit.\n// Source: Element/Common/Configuration/Source/Surface/**/*.rs\n// Schema: land.type-shape-catalog/1\n\n",
		);

		let _ = writeln!(
			Out,
			"pub const SCHEMA:&str = \"land.type-shape-catalog/1\";\n"
		);

		let _ = writeln!(Out, "pub const COUNT:usize = {};\n", self.Count());

		Out.push_str("pub fn Rows() -> Vec<crate::Surface::TypeShape::ShapeDescription> {\n\tvec![\n");

		for Shape in &self.Rows {
			Out.push_str("\t\tcrate::Surface::TypeShape::ShapeDescription {\n");

			let _ = writeln!(
				Out,
				"\t\t\tID: \"{}\".to_string(),",
				Escape(&Shape.ID)
			);

			let _ = writeln!(
				Out,
				"\t\t\tName: \"{}\".to_string(),",
				Escape(&Shape.Name)
			);

			let _ = writeln!(
				Out,
				"\t\t\tModule: \"{}\".to_string(),",
				Escape(&Shape.Module)
			);

			let _ = writeln!(
				Out,
				"\t\t\tKind: crate::Surface::TypeShape::ShapeDescriptionKind::Enum::{},",
				Shape.Kind.As_Str()
			);

			Out.push_str("\t\t\tMembers: vec![\n");

			for Member in &Shape.Members {
				let _ = writeln!(
					Out,
					"\t\t\t\tcrate::Surface::TypeShape::ShapeDescriptionMember {{ Name: \"{}\".to_string(), Kind: crate::Surface::TypeShape::ShapeDescriptionKind::Enum::{}, Type: \"{}\".to_string(), Optional: {} }},",
					Escape(&Member.Name),
					Member.Kind.As_Str(),
					Escape(&Member.Type),
					Member.Optional
				);
			}

			Out.push_str("\t\t\t],\n");

			let _ = writeln!(
				Out,
				"\t\t\tSource: \"{}\".to_string(),",
				Escape(&Shape.Source)
			);

			let _ = writeln!(
				Out,
				"\t\t\tProvenance: \"{}\".to_string(),",
				Escape(&Shape.Provenance)
			);

			Out.push_str("\t\t},\n");
		}

		Out.push_str("\t]\n}\n\npub fn Visit<V: FnMut(&crate::Surface::TypeShape::ShapeDescription)>(Visitor: &mut V) {\n\tfor Shape in Rows() { Visitor(&Shape); }\n}\n");

		Out
	}

	/// Emits the TypeScript catalog projection (`TYPE_SHAPE_COUNT`/rows through
	/// typed `Syntactic::TypeScript::Emit::Module` const sections; OXC prints
	/// the array as `as const`).
	pub fn Render_Ts(&self) -> String {
		let Rows: Vec<Value> = self
			.Rows
			.iter()
			.map(|Shape| {
				Value::InlineObject(vec![
					(String::from("id"), Value::String(Shape.ID.clone())),
					(String::from("name"), Value::String(Shape.Name.clone())),
					(
						String::from("module"),
						Value::String(Shape.Module.clone()),
					),
					(
						String::from("kind"),
						Value::String(Shape.Kind.As_Str().to_string()),
					),
					(
						String::from("members"),
						Value::Number(Shape.Members.len() as f64),
					),
				])
			})
			.collect();

		let Sections = vec![
			Section::Text("// Generated by Maintain DeriveTransport::Transport::Project::TypeShape; do not edit.\n// Schema: land.type-shape-catalog/1\n\n"),
			Section::Const(
				"TYPE_SHAPE_COUNT",
				true,
				None,
				None,
				Value::Number(self.Count() as f64),
			),
			Section::Const(
				"TYPE_SHAPE_ROWS",
				true,
				None,
				None,
				Value::AsConst(Box::new(Value::Array_Inline(Rows))),
			),
		];

		Module::Fn(Sections)
			.expect("TypeShape catalog TypeScript module renders")
	}

	/// Projects every self-description row onto the canonical
	/// `Notice<TypeShapeKind>` row.
	pub fn To_Notices(&self) -> Vec<crate::Notice::TypeShape> {
		self.Rows.iter().map(|Each| Each.To_Notice()).collect()
	}
}

fn Escape(Text: &str) -> String {
	Text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

use std::fmt::Write;

use Syntactic::TypeScript::{
	Emit::{Module, Section},
	Model::Value::ModelValueEnum as Value,
};
