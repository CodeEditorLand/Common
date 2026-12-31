//! # SurfaceTaxonomy::TypeShape: the normalized TypeScript shape and type-reference model
//!
//! ## Contract
//!
//! - `TypeKind::Enum` is the closed family of normalized TypeScript shapes:
//!   `Primitive`, `Interface`, `Class`, `Enum`, `Const`, `Function`, `Alias`,
//!   `Namespace`, `Event`, `Overload`, `Generic`, `Union`, `Intersection`,
//!   `Optional`, `Thenable`, `URI`, `Bytes`, `Disposable`,
//!   `CancellationToken`, `Array`, `Tuple`, `Record`, `Literal`, `Reference`,
//!   `TypeParameter` and `Unknown`.
//! - `TypeRef` is the recursive typed type reference (kind, name, arguments,
//!   optional/readonly/rest flags, union/intersection cases, members, parameters,
//!   return and overloads); `TypeSignature` is one callable signature;
//!   `TypeMember`, `TypeParameter`, `TypeArgument`, `UnionCase`, `Overload`,
//!   `EventType`, `ThenableType`, `URIType`, `BytesType`, `DisposableType`,
//!   `CancellationTokenType`, `Namespace` and `GenericBinding` are the typed
//!   structural rows.
//! - `DeclarationKind::Enum` (`Interface`, `Class`, `Enum`, `Const`, `Function`,
//!   `Alias`, `Namespace`, `Event`, `Variable`) classifies a declaration;
//!   `MemberKind::Enum` and `Optionality::Enum` classify members and modifiers.
//! - `Parse::Type_Ref` and `Parse::Signature` normalize upstream TypeScript
//!   type text (already extracted by Rest facts) into the typed model; they never
//!   read files and never produce an untyped property bag.
//! - `Samples` carries one representative input per `TypeKind` so the
//!   exhaustiveness validator can prove every closed kind is reachable.
//! - The canonical row is `crate::Notice::TypeShape` (`Notice<TypeShapeKind>`)
//!   with `Surface::Schema::TypeShape::Struct` as its body; the rich normalized
//!   fields and the single `TypeRef`/`TypeMember` definitions below are owned
//!   here. `TypeShape` is an alias of the canonical Notice row, not a second
//!   parallel struct; `Surface::TypeShape` keeps compatibility projections.
//!
//! ## Limits
//!
//! - Text normalization only: resolving a named `Reference` to its declaration
//!   kind is the declaration catalog's join (`Fact::DeclarationFact`), not this
//!   parser's.

/// The closed family of normalized TypeScript type and declaration shapes.
pub mod TypeKind {
	/// One normalized shape kind.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
	pub enum Enum {
		Primitive,
		Interface,
		Class,
		Enum,
		Const,
		Function,
		Alias,
		Namespace,
		Event,
		Overload,
		Generic,
		Union,
		Intersection,
		Optional,
		Thenable,
		URI,
		Bytes,
		Disposable,
		CancellationToken,
		Array,
		Tuple,
		Record,
		Literal,
		Reference,
		TypeParameter,
		Unknown,
	}

	impl Enum {
		/// Every type kind in stable taxonomy order.
		pub const ALL:&[Enum] = &[
			Enum::Primitive,
			Enum::Interface,
			Enum::Class,
			Enum::Enum,
			Enum::Const,
			Enum::Function,
			Enum::Alias,
			Enum::Namespace,
			Enum::Event,
			Enum::Overload,
			Enum::Generic,
			Enum::Union,
			Enum::Intersection,
			Enum::Optional,
			Enum::Thenable,
			Enum::URI,
			Enum::Bytes,
			Enum::Disposable,
			Enum::CancellationToken,
			Enum::Array,
			Enum::Tuple,
			Enum::Record,
			Enum::Literal,
			Enum::Reference,
			Enum::TypeParameter,
			Enum::Unknown,
		];

		/// Canonical type-kind label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Primitive => "Primitive",
				Enum::Interface => "Interface",
				Enum::Class => "Class",
				Enum::Enum => "Enum",
				Enum::Const => "Const",
				Enum::Function => "Function",
				Enum::Alias => "Alias",
				Enum::Namespace => "Namespace",
				Enum::Event => "Event",
				Enum::Overload => "Overload",
				Enum::Generic => "Generic",
				Enum::Union => "Union",
				Enum::Intersection => "Intersection",
				Enum::Optional => "Optional",
				Enum::Thenable => "Thenable",
				Enum::URI => "URI",
				Enum::Bytes => "Bytes",
				Enum::Disposable => "Disposable",
				Enum::CancellationToken => "CancellationToken",
				Enum::Array => "Array",
				Enum::Tuple => "Tuple",
				Enum::Record => "Record",
				Enum::Literal => "Literal",
				Enum::Reference => "Reference",
				Enum::TypeParameter => "TypeParameter",
				Enum::Unknown => "Unknown",
			}
		}

		/// Parses the canonical type-kind label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}

		/// Whether the kind is a named declaration shape.
		pub const fn Is_Declaration(self) -> bool {
			matches!(
				self,
				Enum::Interface
					| Enum::Class
					| Enum::Enum
					| Enum::Const
					| Enum::Function
					| Enum::Alias
					| Enum::Namespace
					| Enum::Event
			)
		}

		/// Whether the kind is a structural type combinator.
		pub const fn Is_Structural(self) -> bool {
			matches!(
				self,
				Enum::Generic
					| Enum::Union
					| Enum::Intersection
					| Enum::Optional
					| Enum::Thenable
					| Enum::Array
					| Enum::Tuple
					| Enum::Record
			)
		}
	}

	impl Default for Enum {
		fn default() -> Self { Enum::Unknown }
	}
}

/// Closed declaration kinds of upstream TypeScript sources.
pub mod DeclarationKind {
	/// One declaration kind in `vscode.d.ts` / `extHost*.ts`.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
	pub enum Enum {
		Interface,
		Class,
		Enum,
		Const,
		Function,
		Alias,
		Namespace,
		Event,
		Variable,
	}

	impl Enum {
		/// Every declaration kind in stable order.
		pub const ALL:&[Enum] = &[
			Enum::Interface,
			Enum::Class,
			Enum::Enum,
			Enum::Const,
			Enum::Function,
			Enum::Alias,
			Enum::Namespace,
			Enum::Event,
			Enum::Variable,
		];

		/// Canonical declaration-kind label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Interface => "Interface",
				Enum::Class => "Class",
				Enum::Enum => "Enum",
				Enum::Const => "Const",
				Enum::Function => "Function",
				Enum::Alias => "Alias",
				Enum::Namespace => "Namespace",
				Enum::Event => "Event",
				Enum::Variable => "Variable",
			}
		}

		/// Parses the canonical declaration-kind label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}

		/// The normalized type kind of this declaration.
		pub const fn Type_Kind(self) -> super::TypeKind::Enum {
			match self {
				Enum::Interface => super::TypeKind::Enum::Interface,
				Enum::Class => super::TypeKind::Enum::Class,
				Enum::Enum => super::TypeKind::Enum::Enum,
				Enum::Const => super::TypeKind::Enum::Const,
				Enum::Function => super::TypeKind::Enum::Function,
				Enum::Alias => super::TypeKind::Enum::Alias,
				Enum::Namespace => super::TypeKind::Enum::Namespace,
				Enum::Event => super::TypeKind::Enum::Event,
				Enum::Variable => super::TypeKind::Enum::Const,
			}
		}
	}
}

/// Closed member kinds of a declared shape.
pub mod MemberKind {
	/// One member kind.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
	pub enum Enum {
		Method,
		Property,
		Event,
		Constructor,
		CallSignature,
		IndexSignature,
		Getter,
		Setter,
		EnumMember,
	}

	impl Enum {
		/// Every member kind in stable order.
		pub const ALL:&[Enum] = &[
			Enum::Method,
			Enum::Property,
			Enum::Event,
			Enum::Constructor,
			Enum::CallSignature,
			Enum::IndexSignature,
			Enum::Getter,
			Enum::Setter,
			Enum::EnumMember,
		];

		/// Canonical member-kind label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Method => "Method",
				Enum::Property => "Property",
				Enum::Event => "Event",
				Enum::Constructor => "Constructor",
				Enum::CallSignature => "CallSignature",
				Enum::IndexSignature => "IndexSignature",
				Enum::Getter => "Getter",
				Enum::Setter => "Setter",
				Enum::EnumMember => "EnumMember",
			}
		}

		/// Parses the canonical member-kind label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}
	}

	impl Default for Enum {
		fn default() -> Self { Enum::Property }
	}
}

/// Closed optionality/readonly modifiers of a member or parameter.
pub mod Optionality {
	/// One optionality modifier.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
	pub enum Enum {
		Required,
		Optional,
		Rest,
		Readonly,
		ReadonlyOptional,
	}

	impl Enum {
		/// Every optionality modifier in stable order.
		pub const ALL:&[Enum] = &[
			Enum::Required,
			Enum::Optional,
			Enum::Rest,
			Enum::Readonly,
			Enum::ReadonlyOptional,
		];

		/// Canonical optionality label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Required => "Required",
				Enum::Optional => "Optional",
				Enum::Rest => "Rest",
				Enum::Readonly => "Readonly",
				Enum::ReadonlyOptional => "ReadonlyOptional",
			}
		}

		/// Parses the canonical optionality label.
		pub fn From_Str(Text:&str) -> Option<Self> {
			Self::ALL.iter().copied().find(|Each| Each.As_Str() == Text)
		}

		/// Whether the member can be omitted.
		pub const fn Is_Optional(self) -> bool {
			matches!(self, Enum::Optional | Enum::ReadonlyOptional | Enum::Rest)
		}
	}

	impl Default for Enum {
		fn default() -> Self { Enum::Required }
	}
}

/// A recursive typed type reference.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct TypeRef {
	/// Normalized type kind.
	pub Kind:TypeKind::Enum,

	/// Named type or literal text.
	pub Name:String,

	/// Generic type arguments.
	pub Arguments:Vec<TypeRef>,

	/// Optional modifier (`?`).
	pub Optional:bool,

	/// Readonly modifier (`readonly`).
	pub Readonly:bool,

	/// Rest modifier (`...`).
	pub Rest:bool,

	/// Union cases or intersection members.
	pub Cases:Vec<TypeRef>,

	/// Object-literal members.
	pub Members:Vec<TypeMember>,

	/// Callable parameters (function types).
	pub Parameters:Vec<TypeParameter>,

	/// Callable return types (0 or 1 entry).
	pub Return:Vec<TypeRef>,

	/// Callable overloads.
	pub Overloads:Vec<Overload>,
}

impl TypeRef {
	/// Whether this reference is a normalized shape of the given kind.
	pub fn Is_Kind(&self, Kind:TypeKind::Enum) -> bool { self.Kind == Kind }

	/// Whether any nested reference (arguments, cases, members, parameters,
	/// return or overloads) has the given kind.
	pub fn Contains(&self, Kind:TypeKind::Enum) -> bool {
		if self.Kind == Kind {
			return true;
		}

		if self.Arguments.iter().any(|Each| Each.Contains(Kind)) {
			return true;
		}

		if self.Cases.iter().any(|Each| Each.Contains(Kind)) {
			return true;
		}

		if self.Members.iter().any(|Each| Each.Type.Contains(Kind)) {
			return true;
		}

		if self.Parameters.iter().any(|Each| Each.Type.Contains(Kind)) {
			return true;
		}

		if self.Return.iter().any(|Each| Each.Contains(Kind)) {
			return true;
		}

		self.Overloads.iter().any(|Each| Each.Return.Contains(Kind))
	}
}

/// One member of a declared or literal object shape.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct TypeMember {
	/// Member name.
	pub Name:String,

	/// Member kind.
	pub Kind:MemberKind::Enum,

	/// Member type reference.
	pub Type:TypeRef,

	/// Optionality/readonly modifier.
	pub Optionality:Optionality::Enum,
}

/// One type parameter or callable parameter.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct TypeParameter {
	/// Parameter name.
	pub Name:String,

	/// Parameter type reference.
	pub Type:TypeRef,

	/// Optional modifier (`?`).
	pub Optional:bool,

	/// Rest modifier (`...`).
	pub Rest:bool,

	/// Default type text (empty when absent).
	pub Default:String,

	/// Constraint text (empty when absent).
	pub Constraint:String,
}

/// One generic type argument.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct TypeArgument {
	/// Argument type reference.
	pub Type:TypeRef,
}

/// One union case.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct UnionCase {
	/// Case type reference.
	pub Type:TypeRef,
}

/// One callable overload.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Overload {
	/// Overload type parameters.
	pub TypeParameters:Vec<TypeParameter>,

	/// Overload parameters.
	pub Parameters:Vec<TypeParameter>,

	/// Overload return type.
	pub Return:TypeRef,
}

/// One typed event shape.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct EventType {
	/// Event name.
	pub Name:String,

	/// Event payload reference.
	pub Payload:TypeRef,
}

/// One typed Thenable/Promise shape.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct ThenableType {
	/// Awaited inner type.
	pub Inner:TypeRef,
}

/// One typed URI shape.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct URIType {
	/// Original type text.
	pub Text:String,
}

/// One typed byte-buffer shape.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct BytesType {
	/// Original type text.
	pub Text:String,
}

/// One typed Disposable shape.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct DisposableType {
	/// Original type text.
	pub Text:String,
}

/// One typed CancellationToken shape.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct CancellationTokenType {
	/// Original type text.
	pub Text:String,
}

/// One typed namespace shape.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Namespace {
	/// Namespace name.
	pub Name:String,

	/// Namespace members.
	pub Members:Vec<TypeMember>,
}

/// One generic parameter-to-argument binding.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct GenericBinding {
	/// Generic parameter name.
	pub Parameter:String,

	/// Bound argument reference.
	pub Argument:TypeRef,
}

/// One normalized callable signature.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct TypeSignature {
	/// Signature type parameters.
	pub TypeParameters:Vec<TypeParameter>,

	/// Signature parameters.
	pub Parameters:Vec<TypeParameter>,

	/// Return type.
	pub Return:TypeRef,

	/// Overloads when the declaration has multiple signatures.
	pub Overloads:Vec<Overload>,

	/// Original signature text.
	pub Text:String,
}

/// Canonical Notice row for normalized TypeShape taxonomy facts.
pub type TypeShape = crate::Notice::TypeShape;

/// Compatibility alias for the canonical `Notice<TypeShapeKind>` row.
pub type TypeShapeStruct = crate::Notice::TypeShape;

/// Compatibility alias for the canonical schema TypeShape body.
pub type TypeShapeRow = super::super::Surface::Schema::TypeShape::Struct;

impl Default for crate::Notice::TypeShape {
	fn default() -> Self {
		Self::From_Body(
			String::new(),
			super::super::Surface::Schema::TypeShape::Struct::default(),
		)
	}
}

impl std::ops::Deref for crate::Notice::TypeShape {
	type Target = super::super::Surface::Schema::TypeShape::Struct;

	fn deref(&self) -> &Self::Target { &self.Body }
}

impl std::ops::DerefMut for crate::Notice::TypeShape {
	fn deref_mut(&mut self) -> &mut Self::Target { &mut self.Body }
}

impl crate::Notice::Notice<crate::Notice::TypeShapeKind> {
	/// The normalized type kind of this declaration; multiple overloads
	/// normalize to `Overload`.
	pub fn Kind(&self) -> TypeKind::Enum {
		match self.Body.Overloads.len() > 1
			|| self.Body.Signature.Overloads.len() > 1
		{
			true => TypeKind::Enum::Overload,

			false => self.Body.Declaration.Type_Kind(),
		}
	}
}

/// One representative input proving a closed `TypeKind` is reachable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample {
	/// Expected normalized kind.
	pub Kind:TypeKind::Enum,

	/// Representative type text or declaration text.
	pub Text:&'static str,

	/// Declaration kind when the sample is a declaration; `None` for type text.
	pub Declaration:Option<DeclarationKind::Enum>,
}

/// One representative input per `TypeKind`.
pub fn Samples() -> Vec<Sample> {
	vec![
		Sample { Kind:TypeKind::Enum::Primitive, Text:"string", Declaration:None },
		Sample { Kind:TypeKind::Enum::Interface, Text:"export interface Shape { value: string }", Declaration:Some(DeclarationKind::Enum::Interface) },
		Sample { Kind:TypeKind::Enum::Class, Text:"export class Shape { }", Declaration:Some(DeclarationKind::Enum::Class) },
		Sample { Kind:TypeKind::Enum::Enum, Text:"export enum Shape { A, B }", Declaration:Some(DeclarationKind::Enum::Enum) },
		Sample { Kind:TypeKind::Enum::Const, Text:"export const shape: string", Declaration:Some(DeclarationKind::Enum::Const) },
		Sample { Kind:TypeKind::Enum::Function, Text:"export function shape(value: string): void", Declaration:Some(DeclarationKind::Enum::Function) },
		Sample { Kind:TypeKind::Enum::Alias, Text:"export type Shape = string", Declaration:Some(DeclarationKind::Enum::Alias) },
		Sample { Kind:TypeKind::Enum::Namespace, Text:"export namespace shape { }", Declaration:Some(DeclarationKind::Enum::Namespace) },
		Sample { Kind:TypeKind::Enum::Event, Text:"export const onDidChange: Event<string>", Declaration:Some(DeclarationKind::Enum::Event) },
		Sample { Kind:TypeKind::Enum::Overload, Text:"export function shape(value: string): void\nexport function shape(value: number): void", Declaration:Some(DeclarationKind::Enum::Function) },
		Sample { Kind:TypeKind::Enum::Generic, Text:"Map<string, number>", Declaration:None },
		Sample { Kind:TypeKind::Enum::Union, Text:"string | number", Declaration:None },
		Sample { Kind:TypeKind::Enum::Intersection, Text:"A & B", Declaration:None },
		Sample { Kind:TypeKind::Enum::Optional, Text:"string?", Declaration:None },
		Sample { Kind:TypeKind::Enum::Thenable, Text:"Thenable<string>", Declaration:None },
		Sample { Kind:TypeKind::Enum::URI, Text:"Uri", Declaration:None },
		Sample { Kind:TypeKind::Enum::Bytes, Text:"Uint8Array", Declaration:None },
		Sample { Kind:TypeKind::Enum::Disposable, Text:"Disposable", Declaration:None },
		Sample { Kind:TypeKind::Enum::CancellationToken, Text:"CancellationToken", Declaration:None },
		Sample { Kind:TypeKind::Enum::Array, Text:"string[]", Declaration:None },
		Sample { Kind:TypeKind::Enum::Tuple, Text:"[string, number]", Declaration:None },
		Sample { Kind:TypeKind::Enum::Record, Text:"{ value: string }", Declaration:None },
		Sample { Kind:TypeKind::Enum::Literal, Text:"\"literal\"", Declaration:None },
		Sample { Kind:TypeKind::Enum::Reference, Text:"SomeNamedType", Declaration:None },
		Sample { Kind:TypeKind::Enum::TypeParameter, Text:"T", Declaration:None },
		Sample { Kind:TypeKind::Enum::Unknown, Text:"", Declaration:None },
	]
}

/// Normalizes upstream TypeScript type text and declaration text.
pub mod Parse {
	/// Parses one type expression into a typed `TypeRef`.
	pub fn Type_Ref(Text:&str) -> super::TypeRef {
		let Trimmed = Text.trim();

		if Trimmed.is_empty() {
			return super::TypeRef::default();
		}

		if let Some(Inner) = Trimmed.strip_suffix('?') {
			let Parsed = Type_Ref(Inner);

			return super::TypeRef {
				Kind:super::TypeKind::Enum::Optional,
				Name:String::from("Optional"),
				Arguments:vec![Parsed],
				Optional:true,
				..super::TypeRef::default()
			};
		}

		if let Some(Inner) = Trimmed.strip_prefix("readonly ") {
			let mut Parsed = Type_Ref(Inner);

			Parsed.Readonly = true;

			return Parsed;
		}

		if let Some(Inner) = Trimmed.strip_prefix("...") {
			let mut Parsed = Type_Ref(Inner);

			Parsed.Rest = true;

			return Parsed;
		}

		if let Some((Left, Right)) = Split_Arrow(Trimmed) {
			let Parameters = Parse_Params(&Left);

			let Return = Type_Ref(&Right);

			return super::TypeRef {
				Kind:super::TypeKind::Enum::Function,
				Name:String::from("Function"),
				Parameters,
				Return:vec![Return],
				..super::TypeRef::default()
			};
		}

		let Union = Split_Top(Trimmed, '|');

		if Union.len() > 1 {
			let Cases:Vec<super::TypeRef> = Union.iter().map(|Each| Type_Ref(Each)).collect();

			return super::TypeRef {
				Kind:super::TypeKind::Enum::Union,
				Name:String::from("Union"),
				Cases,
				..super::TypeRef::default()
			};
		}

		let Intersection = Split_Top(Trimmed, '&');

		if Intersection.len() > 1 {
			let Cases:Vec<super::TypeRef> = Intersection.iter().map(|Each| Type_Ref(Each)).collect();

			return super::TypeRef {
				Kind:super::TypeKind::Enum::Intersection,
				Name:String::from("Intersection"),
				Cases,
				..super::TypeRef::default()
			};
		}

		if Trimmed.starts_with('[') && Trimmed.ends_with(']') {
			let Inside = &Trimmed[1..Trimmed.len() - 1];

			let Cases:Vec<super::TypeRef> = Split_Top(Inside, ',').iter().map(|Each| Type_Ref(Each)).collect();

			return super::TypeRef {
				Kind:super::TypeKind::Enum::Tuple,
				Name:String::from("Tuple"),
				Cases,
				..super::TypeRef::default()
			};
		}

		if Trimmed.starts_with('{') && Trimmed.ends_with('}') {
			let Inside = &Trimmed[1..Trimmed.len() - 1];

			return super::TypeRef {
				Kind:super::TypeKind::Enum::Record,
				Name:String::from("Record"),
				Members:Parse_Members(Inside),
				..super::TypeRef::default()
			};
		}

		if let Some(Inner) = Trimmed.strip_suffix("[]") {
			return super::TypeRef {
				Kind:super::TypeKind::Enum::Array,
				Name:String::from("Array"),
				Arguments:vec![Type_Ref(Inner)],
				..super::TypeRef::default()
			};
		}

		if let Some((Name, Arguments)) = Split_Generic(Trimmed) {
			let Args:Vec<super::TypeRef> = Arguments.iter().map(|Each| Type_Ref(Each)).collect();

			let Kind = match Name.as_str() {
				"Thenable" | "Promise" => super::TypeKind::Enum::Thenable,

				"Array" | "ReadonlyArray" => super::TypeKind::Enum::Array,

				"Record" | "Readonly" | "Partial" | "Required" | "Pick" | "Omit" => super::TypeKind::Enum::Record,

				"Event" => super::TypeKind::Enum::Event,

				"Set" | "Map" | "WeakMap" | "WeakSet" => super::TypeKind::Enum::Generic,

				_ => super::TypeKind::Enum::Generic,
			};

			return super::TypeRef {
				Kind,
				Name,
				Arguments:Args,
				..super::TypeRef::default()
			};
		}

		if Is_Literal(Trimmed) {
			return super::TypeRef {
				Kind:super::TypeKind::Enum::Literal,
				Name:Trimmed.to_string(),
				..super::TypeRef::default()
			};
		}

		match Trimmed {
			"string" | "number" | "boolean" | "void" | "undefined" | "null" | "any"
			| "unknown" | "never" | "bigint" | "symbol" | "object" | "this" | "true"
			| "false" => super::TypeRef {
				Kind:super::TypeKind::Enum::Primitive,
				Name:Trimmed.to_string(),
				..super::TypeRef::default()
			},

			"Uri" | "URI" => super::TypeRef {
				Kind:super::TypeKind::Enum::URI,
				Name:Trimmed.to_string(),
				..super::TypeRef::default()
			},

			"Uint8Array" | "ArrayBuffer" | "Buffer" | "Bytes" => super::TypeRef {
				Kind:super::TypeKind::Enum::Bytes,
				Name:Trimmed.to_string(),
				..super::TypeRef::default()
			},

			"Disposable" => super::TypeRef {
				Kind:super::TypeKind::Enum::Disposable,
				Name:Trimmed.to_string(),
				..super::TypeRef::default()
			},

			"CancellationToken" => super::TypeRef {
				Kind:super::TypeKind::Enum::CancellationToken,
				Name:Trimmed.to_string(),
				..super::TypeRef::default()
			},

			"Event" => super::TypeRef {
				Kind:super::TypeKind::Enum::Event,
				Name:Trimmed.to_string(),
				..super::TypeRef::default()
			},

			_ => match Is_Type_Parameter(Trimmed) {
				true => super::TypeRef {
					Kind:super::TypeKind::Enum::TypeParameter,
					Name:Trimmed.to_string(),
					..super::TypeRef::default()
				},

				false => super::TypeRef {
					Kind:super::TypeKind::Enum::Reference,
					Name:Trimmed.to_string(),
					..super::TypeRef::default()
				},
			},
		}
	}

	/// Parses one callable signature text into a typed `TypeSignature`.
	pub fn Signature(Text:&str) -> super::TypeSignature {
		let Trimmed = Text.trim();

		let mut Out = super::TypeSignature {
			Text:Trimmed.to_string(),
			Return:super::TypeRef {
				Kind:super::TypeKind::Enum::Primitive,
				Name:String::from("void"),
				..super::TypeRef::default()
			},
			..super::TypeSignature::default()
		};

		let Open = match Find_Top(Trimmed, '(') {
			Some(Index) => Index,

			None => return Out,
		};

		let Close = match Matching(Trimmed, Open, '(', ')') {
			Some(Index) => Index,

			None => return Out,
		};

		let Prefix = Trimmed[..Open].trim();

		if Prefix.ends_with('>') {
			if let Some(Start) = Prefix.find('<') {
				let Names = &Prefix[Start + 1..Prefix.len() - 1];

				Out.TypeParameters = Split_Top(Names, ',').iter().map(|Each| Parse_Type_Parameter(Each)).collect();
			}
		}

		Out.Parameters = Parse_Params(&Trimmed[Open + 1..Close]);

		let Tail = Trimmed[Close + 1..].trim();

		if let Some(Rest) = Tail.strip_prefix(':') {
			Out.Return = Type_Ref(Rest);
		}

		Out
	}

	/// Normalizes one declaration text into a typed `TypeShape`.
	pub fn Declaration(Name:&str, Declaration:super::DeclarationKind::Enum, Text:&str) -> super::TypeShape {
		let Trimmed = Text.trim();

		let ID = format!("TypeShape:{Name}");

		let Body = crate::Surface::Schema::TypeShape::Struct {
			ID:ID.clone(),
			Kind:Declaration.Type_Kind().As_Str().to_string(),
			TypeSignature:Trimmed.to_string(),
			Owner:String::from("Common"),
			Provenance:String::new(),
			Weight:1,
			Name:Name.to_string(),
			Declaration,
			Signature:super::TypeSignature { Text:Trimmed.to_string(), ..super::TypeSignature::default() },
			..crate::Surface::Schema::TypeShape::Struct::default()
		};

		let mut Out = super::TypeShape::From_Body(ID, Body);

		let Lines:Vec<&str> = Trimmed.lines().map(|Each| Each.trim()).filter(|Each| !Each.is_empty()).collect();

		if Lines.len() > 1 {
			Out.Overloads = Lines.iter().map(|Each| {
				let Sig = Signature(Each);
				super::Overload {
					TypeParameters: Sig.TypeParameters,
					Parameters: Sig.Parameters,
					Return: Sig.Return,
				}
			}).collect();
			return Out;
		}

		if Declaration == super::DeclarationKind::Enum::Function {
			Out.Signature = Signature(Trimmed);
			return Out;
		}

		if let Some(Open) = Find_Top(Trimmed, '{') {
			if let Some(Close) = Matching(Trimmed, Open, '{', '}') {
				let Inside = &Trimmed[Open + 1..Close];
				Out.Members = Parse_Members(Inside);
			}
		}

		Out
	}

	fn Is_Literal(Text:&str) -> bool {
		if Text.len() >= 2 && ((Text.starts_with('"') && Text.ends_with('"')) || (Text.starts_with('\'') && Text.ends_with('\'')) || (Text.starts_with('`') && Text.ends_with('`'))) {
			return true;
		}
		!Text.is_empty() && (Text.parse::<f64>().is_ok() || Text.starts_with('-') && Text[1..].parse::<f64>().is_ok())
	}

	fn Is_Type_Parameter(Text:&str) -> bool {
		Text.len() <= 2 && Text.chars().next().map(|Each| Each.is_ascii_uppercase()).unwrap_or(false) && Text.chars().all(|Each| Each.is_ascii_alphanumeric())
	}

	fn Find_Top(Text:&str, Target:char) -> Option<usize> {
		let mut Depth = 0i32;
		let mut Quote:Option<char> = None;
		let mut Escaped = false;
		for (Index, Each) in Text.char_indices() {
			if let Some(Q) = Quote {
				if Escaped { Escaped = false; continue; }
				if Each == '\\' { Escaped = true; continue; }
				if Each == Q { Quote = None; }
				continue;
			}
			if Each == '"' || Each == '\'' || Each == '`' { Quote = Some(Each); continue; }
			if Each == Target && Depth == 0 { return Some(Index); }
			match Each {
				'(' | '[' | '{' | '<' => Depth += 1,
				')' | ']' | '}' | '>' => Depth -= 1,
				_ => {},
			}
		}
		None
	}

	fn Matching(Text:&str, Open:usize, Open_Char:char, Close_Char:char) -> Option<usize> {
		let mut Depth = 0i32;
		let mut Quote:Option<char> = None;
		let mut Escaped = false;
		for (Index, Each) in Text.char_indices() {
			if Index < Open { continue; }
			if let Some(Q) = Quote {
				if Escaped { Escaped = false; continue; }
				if Each == '\\' { Escaped = true; continue; }
				if Each == Q { Quote = None; }
				continue;
			}
			if Each == '"' || Each == '\'' || Each == '`' { Quote = Some(Each); continue; }
			if Each == Open_Char { Depth += 1; }
			if Each == Close_Char { Depth -= 1; if Depth == 0 { return Some(Index); } }
		}
		None
	}

	fn Split_Arrow(Text:&str) -> Option<(String, String)> {
		let Bytes = Text.as_bytes();
		let mut Depth = 0i32;
		let mut Quote:Option<u8> = None;
		let mut Escaped = false;
		let mut Index = 0usize;
		while Index + 1 < Bytes.len() {
			let Byte = Bytes[Index];
			if let Some(Q) = Quote {
				if Escaped { Escaped = false; Index += 1; continue; }
				if Byte == b'\\' { Escaped = true; Index += 1; continue; }
				if Byte == Q { Quote = None; }
				Index += 1; continue;
			}
			if Byte == b'"' || Byte == b'\'' || Byte == b'`' { Quote = Some(Byte); Index += 1; continue; }
			match Byte {
				b'(' | b'[' | b'{' | b'<' => Depth += 1,
				b')' | b']' | b'}' | b'>' => Depth -= 1,
				_ => {},
			}
			if Depth == 0 && Byte == b'=' && Bytes[Index + 1] == b'>' {
				return Some((Text[..Index].trim().to_string(), Text[Index + 2..].trim().to_string()));
			}
			Index += 1;
		}
		None
	}

	fn Split_Top(Text:&str, Separator:char) -> Vec<String> {
		let mut Out:Vec<String> = Vec::new();
		let mut Start = 0usize;
		let mut Depth = 0i32;
		let mut Quote:Option<char> = None;
		let mut Escaped = false;
		for (Index, Each) in Text.char_indices() {
			if let Some(Q) = Quote {
				if Escaped { Escaped = false; continue; }
				if Each == '\\' { Escaped = true; continue; }
				if Each == Q { Quote = None; }
				continue;
			}
			if Each == '"' || Each == '\'' || Each == '`' { Quote = Some(Each); continue; }
			match Each {
				'(' | '[' | '{' | '<' => Depth += 1,
				')' | ']' | '}' | '>' => Depth -= 1,
				_ => {},
			}
			if Depth == 0 && Each == Separator {
				Out.push(Text[Start..Index].trim().to_string());
				Start = Index + Each.len_utf8();
			}
		}
		Out.push(Text[Start..].trim().to_string());
		Out
	}

	fn Split_Generic(Text:&str) -> Option<(String, Vec<String>)> {
		if !Text.ends_with('>') { return None; }
		let mut Depth = 0i32;
		let mut Open:Option<usize> = None;
		let mut Quote:Option<char> = None;
		let mut Escaped = false;
		for (Index, Each) in Text.char_indices() {
			if let Some(Q) = Quote {
				if Escaped { Escaped = false; continue; }
				if Each == '\\' { Escaped = true; continue; }
				if Each == Q { Quote = None; }
				continue;
			}
			if Each == '"' || Each == '\'' || Each == '`' { Quote = Some(Each); continue; }
			if Each == '<' { if Depth == 0 { Open = Some(Index); } Depth += 1; }
			if Each == '>' { Depth -= 1; }
		}
		let Start = Open?;
		if Depth != 0 { return None; }
		let Name = Text[..Start].trim().to_string();
		let Inside = &Text[Start + 1..Text.len() - 1];
		Some((Name, Split_Top(Inside, ',')))
	}

	fn Parse_Params(Text:&str) -> Vec<super::TypeParameter> {
		let mut Out = Vec::new();
		for Raw in Split_Top(Text, ',') {
			let Trimmed = Raw.trim();
			if Trimmed.is_empty() { continue; }
			let mut Rest = false;
			let mut Work = Trimmed;
			if let Some(Inner) = Work.strip_prefix("...") { Rest = true; Work = Inner.trim(); }
			let (Left, Type_Text, Default) = match Find_Top(Work, ':') {
				Some(Index) => {
					let Left = Work[..Index].trim();
					let Right = Work[Index + 1..].trim();
					let (Type_Text, Default) = match Find_Top(Right, '=') {
						Some(Eq) => (Right[..Eq].trim().to_string(), Right[Eq + 1..].trim().to_string()),
						None => (Right.to_string(), String::new()),
					};
					(Left.to_string(), Type_Text, Default)
				},
				None => (Work.to_string(), String::new(), String::new()),
			};
			let Optional = Left.ends_with('?');
			let Name = Left.trim_end_matches('?').trim().to_string();
			Out.push(super::TypeParameter {
				Name,
				Type: Type_Ref(&Type_Text),
				Optional,
				Rest,
				Default,
				Constraint: String::new(),
			});
		}
		Out
	}

	fn Parse_Type_Parameter(Text:&str) -> super::TypeParameter {
		let Trimmed = Text.trim();
		let (Name, Default) = match Find_Top(Trimmed, '=') {
			Some(Eq) => (Trimmed[..Eq].trim().to_string(), Trimmed[Eq + 1..].trim().to_string()),
			None => (Trimmed.to_string(), String::new()),
		};
		let (Name, Constraint) = match Name.find(" extends ") {
			Some(Index) => (Name[..Index].trim().to_string(), Name[Index + 9..].trim().to_string()),
			None => (Name, String::new()),
		};
		super::TypeParameter {
			Name,
			Type: Type_Ref(&Constraint),
			Optional: false,
			Rest: false,
			Default,
			Constraint,
		}
	}

	fn Parse_Members(Text:&str) -> Vec<super::TypeMember> {
		let mut Out = Vec::new();
		let Normalized = Text.replace('\n', ";");
		for Raw in Split_Top(&Normalized, ';') {
			let Trimmed = Raw.trim();
			if Trimmed.is_empty() { continue; }
			let (Work, Readonly) = match Trimmed.strip_prefix("readonly ") {
				Some(Rest) => (Rest.trim(), true),
				None => (Trimmed, false),
			};
			let (Left, Type_Text) = match Find_Top(Work, ':') {
				Some(Index) => (Work[..Index].trim(), Work[Index + 1..].trim()),
				None => (Work, ""),
			};
			let Optional = Left.ends_with('?');
			let Name = Left.trim_end_matches('?').trim().to_string();
			let Kind = match Left.contains('(') {
				true => super::MemberKind::Enum::Method,
				false => super::MemberKind::Enum::Property,
			};
			let Optionality = match (Readonly, Optional) {
				(true, true) => super::Optionality::Enum::ReadonlyOptional,
				(true, false) => super::Optionality::Enum::Readonly,
				(false, true) => super::Optionality::Enum::Optional,
				(false, false) => super::Optionality::Enum::Required,
			};
			Out.push(super::TypeMember { Name, Kind, Type: Type_Ref(Type_Text), Optionality });
		}
		Out
	}
}

impl Default for DeclarationKind::Enum {
	fn default() -> Self { DeclarationKind::Enum::Interface }
}
