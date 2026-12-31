//! # Surface::TypeShape: self-description of the framework's own types as TypeShape/SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - `TypeKind::Enum` is the closed declaration kind (`Struct`, `Enum`, `Trait`,
//!   `Function`, `Module`, `Alias`, `Constant`, `Field`, `Variant`).
//! - The canonical typed row is `crate::Notice::TypeShape`
//!   (`Notice<TypeShapeKind>`) whose body is `Surface::Schema::TypeShape::Struct`.
//!   Rich `TypeRef`/`TypeMember` are owned once by `SurfaceTaxonomy::TypeShape`
//!   and re-exported here. The local `TypeShape`/`TypeMember` structs and
//!   `ShapeCatalog` remain compatibility projections for the Maintain
//!   self-description scanner and generated `TypeShapeCatalog` consumers; each
//!   projects to the canonical row through `To_Notice`/`To_Notices`.
//! - `CoreType::Enum` is the closed set of core framework types the catalog must
//!   describe (`SurfaceDescriptor`, `Surface`, `Bridge`, `Node`, `Edge`, `Graph`,
//!   `Kind`, `Relation`, `TypeShape`, `TypeRef`, `OwnerGate`, `Codec`, `Router`,
//!   `Scope`, `EffectLedger`, `Provenance`, `Gate`, `Measurement`,
//!   `VerifiedContractUnit`); `Symbols()` lists the accepted source symbols
//!   (aliases such as `SurfaceUnit`/`FunctionalityUnit` satisfy
//!   `VerifiedContractUnit`).
//! - `ShapeCatalog` owns the derived rows, `Count`, `Visit` (visitor),
//!   `Validate`, `Coverage`, `Describe` (to `SurfaceDescriptor` rows),
//!   `Measure` (weighted `Measurement`), `Gaps` (via `Closure::Plan`) and
//!   `Render_Rust`/`Render_Ts` (ALL/COUNT/visitor projections).
//! - `Describe` rows are `BuildDerivation`/`Derivation` rows with derived source
//!   (`Element/...`), concrete tests/certificate anchors, `Verified` state and
//!   `Native`/`Static` implementation/verification, so they validate through
//!   `Validate::Rows`, conform through `Closure::Conform::Rows` and close with
//!   zero `Closure::Plan` gaps.
//!
//! ## Limits
//!
//! - Declaration model only; the catalog rows are derived from the framework's
//!   own source by `DeriveTransport::Transport::Project::TypeShape` (Maintain)
//!   and emitted into the generated catalog projection. The type names describe
//!   the framework; runtime transport/dispatch stay with the owning Elements.

/// Closed declaration kind of one framework type shape.
pub mod TypeKind {
	/// One declaration kind.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
	pub enum Enum {
		Struct,
		Enum,
		Trait,
		Function,
		Module,
		Alias,
		Constant,
		Field,
		Variant,
	}

	impl Enum {
		/// Every declaration kind in stable order.
		pub const ALL:&[Enum] = &[
			Enum::Struct,
			Enum::Enum,
			Enum::Trait,
			Enum::Function,
			Enum::Module,
			Enum::Alias,
			Enum::Constant,
			Enum::Field,
			Enum::Variant,
		];

		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Struct => "Struct",
				Enum::Enum => "Enum",
				Enum::Trait => "Trait",
				Enum::Function => "Function",
				Enum::Module => "Module",
				Enum::Alias => "Alias",
				Enum::Constant => "Constant",
				Enum::Field => "Field",
				Enum::Variant => "Variant",
			}
		}

		/// Parses the canonical label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}
	}
}

/// Compatibility alias: the one rich `TypeRef` model is owned by
/// `SurfaceTaxonomy::TypeShape`.
pub type TypeRef = crate::SurfaceTaxonomy::TypeShape::TypeRef;

/// One typed member (field, variant, associated item) of a `TypeShape`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TypeMember {
	pub Name:String,

	pub Kind:TypeKind::Enum,

	pub Type:String,

	pub Optional:bool,
}

/// One framework declaration shape (a TypeShape row).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TypeShape {
	pub ID:String,

	pub Name:String,

	pub Module:String,

	pub Kind:TypeKind::Enum,

	pub Members:Vec<TypeMember>,

	pub Source:String,

	pub Provenance:String,
}

impl TypeShape {
	/// Canonical address `TypeShape:<Module>.<Name>`.
	pub fn Key(&self) -> String {
		format!("TypeShape:{}.{}", self.Module, self.Name)
	}

	/// Canonical typed signature (`Kind<Member:Type,...>`).
	pub fn TypeSignature(&self) -> String {
		let Members:Vec<String> = self
			.Members
			.iter()
			.map(|Each| format!("{}:{}", Each.Name, Each.Type))
			.collect();

		format!("{}<{}>", self.Kind.As_Str(), Members.join(","))
	}

	/// Projects this compatibility row onto the canonical `Notice<TypeShapeKind>` row.
	pub fn To_Notice(&self) -> crate::Notice::TypeShape {
		let ID = self.ID.clone();

		let Body = crate::Surface::Schema::TypeShape::Struct {
			ID:ID.clone(),
			Kind:self.Kind.As_Str().to_string(),
			TypeSignature:self.TypeSignature(),
			Owner:String::from("Common"),
			Provenance:self.Provenance.clone(),
			Weight:1,
			Name:self.Name.clone(),
			Declaration:Self::Declaration_Of(self.Kind),
			Signature:crate::SurfaceTaxonomy::TypeShape::TypeSignature {
				Text:self.TypeSignature(),
				..crate::SurfaceTaxonomy::TypeShape::TypeSignature::default()
			},
			Members:self.Members.iter().map(|Each| Each.To_Rich()).collect(),
			Namespace:self.Module.clone(),
			Source:self.Source.clone(),
			..crate::Surface::Schema::TypeShape::Struct::default()
		};

		crate::Notice::TypeShape::From_Body(ID, Body)
	}

	fn Declaration_Of(Kind:TypeKind::Enum) -> crate::SurfaceTaxonomy::TypeShape::DeclarationKind::Enum {
		use crate::SurfaceTaxonomy::TypeShape::DeclarationKind::Enum as Rich;

		match Kind {
			TypeKind::Enum::Struct => Rich::Class,
			TypeKind::Enum::Enum => Rich::Enum,
			TypeKind::Enum::Trait => Rich::Interface,
			TypeKind::Enum::Function => Rich::Function,
			TypeKind::Enum::Module => Rich::Namespace,
			TypeKind::Enum::Alias => Rich::Alias,
			TypeKind::Enum::Constant => Rich::Const,
			TypeKind::Enum::Field => Rich::Variable,
			TypeKind::Enum::Variant => Rich::Enum,
		}
	}
}

impl TypeMember {
	/// Projects this compatibility member onto the rich `TypeMember` owner.
	pub fn To_Rich(&self) -> crate::SurfaceTaxonomy::TypeShape::TypeMember {
		use crate::SurfaceTaxonomy::TypeShape::{MemberKind, Optionality};

		let Kind = match self.Kind {
			TypeKind::Enum::Function => MemberKind::Enum::Method,
			TypeKind::Enum::Variant => MemberKind::Enum::EnumMember,
			_ => MemberKind::Enum::Property,
		};

		let Modifier = match self.Optional {
			true => Optionality::Enum::Optional,
			false => Optionality::Enum::Required,
		};

		crate::SurfaceTaxonomy::TypeShape::TypeMember {
			Name:self.Name.clone(),
			Kind,
			Type:crate::SurfaceTaxonomy::TypeShape::Parse::Type_Ref(&self.Type),
			Optionality:Modifier,
		}
	}
}

impl From<&TypeShape> for crate::Notice::TypeShape {
	fn from(Value:&TypeShape) -> Self { Value.To_Notice() }
}

impl From<TypeShape> for crate::Notice::TypeShape {
	fn from(Value:TypeShape) -> Self { Value.To_Notice() }
}

/// Closed set of core framework types the self-description catalog must cover.
pub mod CoreType {
	/// One core framework type.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
	pub enum Enum {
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
		VerifiedContractUnit,
	}

	impl Enum {
		/// Every core framework type in stable order.
		pub const ALL:&[Enum] = &[
			Enum::SurfaceDescriptor,
			Enum::Surface,
			Enum::Bridge,
			Enum::Node,
			Enum::Edge,
			Enum::Graph,
			Enum::Kind,
			Enum::Relation,
			Enum::TypeShape,
			Enum::TypeRef,
			Enum::OwnerGate,
			Enum::Codec,
			Enum::Router,
			Enum::Scope,
			Enum::EffectLedger,
			Enum::Provenance,
			Enum::Gate,
			Enum::Measurement,
			Enum::VerifiedContractUnit,
		];

		/// Canonical label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::SurfaceDescriptor => "SurfaceDescriptor",
				Enum::Surface => "Surface",
				Enum::Bridge => "Bridge",
				Enum::Node => "Node",
				Enum::Edge => "Edge",
				Enum::Graph => "Graph",
				Enum::Kind => "Kind",
				Enum::Relation => "Relation",
				Enum::TypeShape => "TypeShape",
				Enum::TypeRef => "TypeRef",
				Enum::OwnerGate => "OwnerGate",
				Enum::Codec => "Codec",
				Enum::Router => "Router",
				Enum::Scope => "Scope",
				Enum::EffectLedger => "EffectLedger",
				Enum::Provenance => "Provenance",
				Enum::Gate => "Gate",
				Enum::Measurement => "Measurement",
				Enum::VerifiedContractUnit => "VerifiedContractUnit",
			}
		}

		/// Source symbols that satisfy this core type (aliases included).
		pub const fn Symbols(self) -> &'static [&'static str] {
			match self {
				Enum::SurfaceDescriptor => &["SurfaceDescriptor", "SurfaceUnit", "FunctionalityUnit"],
				Enum::Surface => &["Surface"],
				Enum::Bridge => &["Bridge"],
				Enum::Node => &["Node"],
				Enum::Edge => &["Edge"],
				Enum::Graph => &["Graph"],
				Enum::Kind => &["Kind"],
				Enum::Relation => &["Relation"],
				Enum::TypeShape => &["TypeShape"],
				Enum::TypeRef => &["TypeRef"],
				Enum::OwnerGate => &["OwnerGate"],
				Enum::Codec => &["Codec"],
				Enum::Router => &["Router"],
				Enum::Scope => &["Scope"],
				Enum::EffectLedger => &["EffectLedger"],
				Enum::Provenance => &["Provenance"],
				Enum::Gate => &["Gate"],
				Enum::Measurement => &["Measurement", "SurfaceMeasurement"],
				Enum::VerifiedContractUnit => &["VerifiedContractUnit", "SurfaceUnit", "FunctionalityUnit"],
			}
		}
	}
}

/// Visitor over derived `TypeShape` rows.
pub trait Visitor {
	fn Visit(&self, Shape:&TypeShape);
}

/// Compatibility catalog of framework type-shape projections (ALL/COUNT/visitor
/// source); `To_Notices` projects every row to the canonical `Notice<TypeShapeKind>`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShapeCatalog {
	pub Rows:Vec<TypeShape>,
}

impl ShapeCatalog {
	/// Builds a catalog from derived rows.
	pub fn New(Rows:Vec<TypeShape>) -> Self { Self { Rows } }

	/// Number of shapes in the catalog.
	pub fn Count(&self) -> usize { self.Rows.len() }

	/// Visits every shape in catalog order.
	pub fn Visit<V:Visitor>(&self, Visitor:&V) {
		for Shape in &self.Rows { Visitor.Visit(Shape); }
	}

	/// Finds the first shape carrying `Symbol` as its name.
	pub fn Find(&self, Symbol:&str) -> Option<&TypeShape> {
		self.Rows.iter().find(|Each| Each.Name == Symbol)
	}

	/// Validates canonical ids, kinds, member kinds and uniqueness.
	pub fn Validate(&self) -> Result<(), String> {
		let mut Seen = std::collections::BTreeSet::new();

		for Shape in &self.Rows {
			for (Name, Value) in [("Name", &Shape.Name), ("Module", &Shape.Module), ("Source", &Shape.Source), ("Provenance", &Shape.Provenance)] {
				if Value.trim().is_empty() {
					return Err(format!("type-shape `{}`: {Name} must not be empty", Shape.ID));
				}
			}

			let Expected = Shape.Key();

			if Shape.ID != Expected {
				return Err(format!("type-shape `{}`: id must be the canonical address `{Expected}`", Shape.ID));
			}

			if !Seen.insert(Shape.ID.clone()) {
				return Err(format!("type-shape `{}` is duplicated", Shape.ID));
			}

			for Member in &Shape.Members {
				if Member.Name.trim().is_empty() {
					return Err(format!("type-shape `{}`: member name must not be empty", Shape.ID));
				}

				let Valid = match Shape.Kind {
					TypeKind::Enum::Struct => Member.Kind == TypeKind::Enum::Field,
					TypeKind::Enum::Enum => Member.Kind == TypeKind::Enum::Variant,
					TypeKind::Enum::Trait => matches!(Member.Kind, TypeKind::Enum::Function | TypeKind::Enum::Alias | TypeKind::Enum::Constant),
					_ => false,
				};

				if !Valid {
					return Err(format!("type-shape `{}`: member `{}` kind `{}` is invalid for shape kind `{}`", Shape.ID, Member.Name, Member.Kind.As_Str(), Shape.Kind.As_Str()));
				}
			}
		}

		Ok(())
	}

	/// Requires every `CoreType` to be described by at least one shape symbol.
	pub fn Coverage(&self) -> Result<(), String> {
		for Core in CoreType::Enum::ALL {
			let Present = Core.Symbols().iter().any(|Symbol| self.Find(Symbol).is_some());

			if !Present {
				return Err(format!("type-shape coverage: missing core framework type `{}` (expected one of {:?})", Core.As_Str(), Core.Symbols()));
			}
		}

		Ok(())
	}

	/// Projects one `SurfaceDescriptor` row per shape (BuildDerivation/Derivation).
	pub fn Describe(&self) -> Vec<super::Descriptor::Struct> {
		let mut Out = Vec::new();

		for Shape in &self.Rows {
			let Member = format!("{}.{}", Shape.Module, Shape.Name);

			let ID = super::Validate::Key(super::Kind::Enum::BuildDerivation, "TypeShape", &Member);

			Out.push(super::Descriptor::Struct {
				ID,
				Kind:super::Kind::Enum::BuildDerivation,
				Pattern:super::Pattern::Enum::Derivation,
				Shape:"TypeShape".to_string(),
				Member,
				TypeSignature:Shape.TypeSignature(),
				Direction:"Local".to_string(),
				Request:String::new(),
				Response:String::new(),
				Event:String::new(),
				Stream:String::new(),
				Handle:String::new(),
				Key:Shape.Key(),
				Codec:"None".to_string(),
				Owner:"Common".to_string(),
				ReplyPolicy:"None".to_string(),
				EffectPolicy:"None".to_string(),
				Guard:"None".to_string(),
				SessionScope:"Stateless".to_string(),
				Capability:"Surface".to_string(),
				Tier:"Common".to_string(),
				Provenance:Shape.Provenance.clone(),
				Certificate:"Maintain.Validate.SurfaceSelfDescribe".to_string(),
				Tests:"Element/Common/Configuration/Source/Surface/Test.rs".to_string(),
				Family:"SurfaceSelf".to_string(),
				Source:Shape.Source.clone(),
				State:super::State::Lifecycle::Enum::Verified,
				Implementation:super::State::Implementation::Enum::Native,
				Verification:super::State::Verification::Enum::Static,
				Weight:1,
				Tile:String::new(),
				Match:"Exact".to_string(),
				Provider:"Native".to_string(),
				RowState:"ProductTile".to_string(),
			});
		}

		Out
	}

	/// Projects every rich TypeShape row to the canonical `Schema::Instance<TypeShapeSchema>`.
	pub fn To_Schema_Instances(&self) -> Vec<super::Schema::Instance<super::Schema::TypeShapeSchema>> {
		self.Rows
			.iter()
			.map(|Shape| {
				super::Schema::Instance::New(
					Shape.ID.clone(),
					super::Schema::TypeShape::Struct {
						ID:Shape.ID.clone(),
						Kind:Shape.Kind.As_Str().to_string(),
						TypeSignature:Shape.TypeSignature(),
						Owner:"Common".to_string(),
						Provenance:Shape.Provenance.clone(),
						Weight:1,
						Name:Shape.Name.clone(),
						Declaration:TypeShape::Declaration_Of(Shape.Kind),
						Namespace:Shape.Module.clone(),
						Source:Shape.Source.clone(),
						..super::Schema::TypeShape::Struct::default()
					},
				)
			})
			.collect()
	}

	/// Weighted measurement over the described rows.
	pub fn Measure(&self) -> super::Measurement::Struct {
		super::Measurement::Struct::Count(&self.Describe())
	}

	/// Open closure gaps over the described rows (expected empty for a closed catalog).
	pub fn Gaps(&self) -> Vec<super::Closure::Plan::Gap> {
		super::Closure::Plan::Collect(&self.Describe())
	}

	/// Emits the typed Rust catalog projection (`ALL`/`COUNT`/`Rows`/`Visit`).
	pub fn Render_Rust(&self) -> String {
		let mut Out = String::from("// Generated by Maintain DeriveTransport::Transport::Project::TypeShape; do not edit.\n// Source: Element/Common/Configuration/Source/Surface/**/*.rs\n// Schema: land.type-shape-catalog/1\n\n");
		let _ = writeln!(Out, "pub const SCHEMA:&str = \"land.type-shape-catalog/1\";\n");
		let _ = writeln!(Out, "pub const COUNT:usize = {};\n", self.Count());
		Out.push_str("pub fn Rows() -> Vec<crate::Surface::TypeShape::TypeShape> {\n\tvec![\n");
		for Shape in &self.Rows {
			Out.push_str("\t\tcrate::Surface::TypeShape::TypeShape {\n");
			let _ = writeln!(Out, "\t\t\tID: \"{}\".to_string(),", Escape(&Shape.ID));
			let _ = writeln!(Out, "\t\t\tName: \"{}\".to_string(),", Escape(&Shape.Name));
			let _ = writeln!(Out, "\t\t\tModule: \"{}\".to_string(),", Escape(&Shape.Module));
			let _ = writeln!(Out, "\t\t\tKind: crate::Surface::TypeShape::TypeKind::Enum::{},", Shape.Kind.As_Str());
			Out.push_str("\t\t\tMembers: vec![\n");
			for Member in &Shape.Members {
				let _ = writeln!(Out, "\t\t\t\tcrate::Surface::TypeShape::TypeMember {{ Name: \"{}\".to_string(), Kind: crate::Surface::TypeShape::TypeKind::Enum::{}, Type: \"{}\".to_string(), Optional: {} }},", Escape(&Member.Name), Member.Kind.As_Str(), Escape(&Member.Type), Member.Optional);
			}
			Out.push_str("\t\t\t],\n");
			let _ = writeln!(Out, "\t\t\tSource: \"{}\".to_string(),", Escape(&Shape.Source));
			let _ = writeln!(Out, "\t\t\tProvenance: \"{}\".to_string(),", Escape(&Shape.Provenance));
			Out.push_str("\t\t},\n");
		}
		Out.push_str("\t]\n}\n\npub fn Visit<V: FnMut(&crate::Surface::TypeShape::TypeShape)>(Visitor: &mut V) {\n\tfor Shape in Rows() { Visitor(&Shape); }\n}\n");
		Out
	}

	/// Emits the TypeScript catalog projection (`TYPE_SHAPE_COUNT`/rows).
	pub fn Render_Ts(&self) -> String {
		let mut Out = String::from("// Generated by Maintain DeriveTransport::Transport::Project::TypeShape; do not edit.\n// Schema: land.type-shape-catalog/1\n\n");
		let _ = writeln!(Out, "export const TYPE_SHAPE_COUNT = {};\n", self.Count());
		Out.push_str("export const TYPE_SHAPE_ROWS = [\n");
		for Shape in &self.Rows {
			let _ = writeln!(Out, "\t{{ id: \"{}\", name: \"{}\", module: \"{}\", kind: \"{}\", members: {} }},", Escape(&Shape.ID), Escape(&Shape.Name), Escape(&Shape.Module), Shape.Kind.As_Str(), Shape.Members.len());
		}
		Out.push_str("] as const;\n");
		Out
	}
}

impl ShapeCatalog {
	/// Projects every compatibility row onto the canonical `Notice<TypeShapeKind>` row.
	pub fn To_Notices(&self) -> Vec<crate::Notice::TypeShape> {
		self.Rows.iter().map(|Each| Each.To_Notice()).collect()
	}
}

fn Escape(Text:&str) -> String {
	Text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

#[cfg(test)]
mod Test {
	use super::{CoreType, ShapeCatalog, TypeKind, TypeMember, TypeShape};

	fn Shape(Module:&str, Name:&str, Kind:TypeKind::Enum, Members:Vec<TypeMember>) -> TypeShape {
		TypeShape {
			ID:format!("TypeShape:{Module}.{Name}"),
			Name:Name.to_string(),
			Module:Module.to_string(),
			Kind,
			Members,
			Source:format!("Element/Common/Configuration/Source/Surface/{Module}.rs"),
			Provenance:"Maintain.DeriveTransport.Project.TypeShape@1".to_string(),
		}
	}

	fn Full() -> ShapeCatalog {
		let mut Rows:Vec<TypeShape> = Vec::new();

		for Core in CoreType::Enum::ALL {
			Rows.push(Shape("Surface::Self", Core.Symbols()[0], TypeKind::Enum::Struct, vec![TypeMember { Name:"Field".to_string(), Kind:TypeKind::Enum::Field, Type:"String".to_string(), Optional:false }]));
		}

		ShapeCatalog::New(Rows)
	}

	#[test]
	fn CatalogValidatesDescribesMeasuresAndCloses() {
		let Catalog = Full();

		assert_eq!(Catalog.Count(), CoreType::Enum::ALL.len());

		assert!(Catalog.Validate().is_ok());

		assert!(Catalog.Coverage().is_ok());

		let Rows = Catalog.Describe();

		assert_eq!(Rows.len(), Catalog.Count());

		assert!(super::super::Validate::Rows(&Rows).is_ok());

		assert!(super::super::Closure::Conform::Rows(&Rows).is_ok());

		assert!(Catalog.Gaps().is_empty());

		assert_eq!(Catalog.Measure().Support_Score, 100.0);

		assert!(Catalog.Render_Rust().contains("pub const COUNT:usize"));

		assert!(Catalog.Render_Ts().contains("export const TYPE_SHAPE_COUNT"));

		let Instances = Catalog.To_Schema_Instances();

		assert_eq!(Instances.len(), Catalog.Count());

		assert!(super::super::Schema::Contract::Validate(&Instances[0]).is_ok());
	}

	#[test]
	fn NegativeControlMissingCoreShapeFailsCoverage() {
		let mut Catalog = Full();

		Catalog.Rows.retain(|Each| Each.Name != "Surface");

		assert!(Catalog.Coverage().is_err());
	}

	#[test]
	fn NegativeControlDuplicateShapeIdFailsValidation() {
		let mut Catalog = Full();

		let Duplicate = Catalog.Rows[0].clone();

		Catalog.Rows.push(Duplicate);

		assert!(Catalog.Validate().is_err());
	}

	#[test]
	fn NegativeControlMisTypedMemberFailsValidation() {
		let mut Catalog = Full();

		Catalog.Rows[0].Kind = TypeKind::Enum::Enum;

		Catalog.Rows[0].Members[0].Kind = TypeKind::Enum::Field;

		assert!(Catalog.Validate().is_err());
	}

	#[test]
	fn NegativeControlOpenGapGetsClosurePlan() {
		let Catalog = ShapeCatalog::New(vec![Shape("Surface::Self", "Surface", TypeKind::Enum::Struct, vec![TypeMember { Name:"Field".to_string(), Kind:TypeKind::Enum::Field, Type:"String".to_string(), Optional:false }])]);

		let mut Rows = Catalog.Describe();

		Rows[0].Implementation = super::super::State::Implementation::Enum::Missing;

		Rows[0].State = super::super::State::Lifecycle::Enum::Described;

		let Gaps = super::super::Closure::Plan::Collect(&Rows);

		assert_eq!(Gaps.len(), 1);

		assert!(!Gaps[0].Steps.is_empty());
	}
}

use std::fmt::Write;
