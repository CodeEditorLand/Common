//! # Telemetry::Schema::Render::Rust: render the generated Rust telemetry-schema projection
//!
//! ## Contract
//!
//! - `Fn() -> Result<String, String>`: renders the checked-in
//!   `Common::Generated::TelemetrySchema` projection from the authored rows with
//!   `quote!` tokens formatted by strict `Hosted::Code::Try_Pretty::Fn`, with the
//!   packed string pool, parallel `u16` columns, accessors, constants and
//!   OTel/1DS mapping table; a token parse failure is returned as `Err` so
//!   Common's build script fails before writing anything.
//! - Pure function; depends only on the authored tables.
//!
//! ## Limits
//!
//! - Emits generated source text only; Common's build script owns writing the
//!   file.

/// Render the checked-in Rust projection from the authored rows.
pub fn Fn() -> Result<String, String> {
	let Packed = Pack::Fn();

	let Event_Count = Packed.Event_Count;

	let Property_Count = Packed.Property_Count;

	let mut Static_Order: Vec<u16> = (0..Event_Count as u16)
		.filter(|Index| {
			!Packed.Pool[Packed.Event_ID[*Index as usize] as usize]
				.contains('{')
		})
		.collect();

	Static_Order.sort_by(|Left, Right| {
		Packed.Pool[Packed.Event_ID[*Left as usize] as usize]
			.cmp(&Packed.Pool[Packed.Event_ID[*Right as usize] as usize])
	});

	let Variants: Vec<Ident> = EVENTS
		.iter()
		.map(|Each| Ident::new(Each.Variant, Span::call_site()))
		.collect();

	let Mark_Variants: Vec<Ident> = MARKS
		.iter()
		.map(|ID| Ident::new(&MarkVariant::Fn(ID), Span::call_site()))
		.collect();

	let Enum_Variants: Vec<TokenStream> = Variants
		.iter()
		.chain(Mark_Variants.iter())
		.map(|Each| quote! { #Each })
		.collect();

	let All_Rows: Vec<TokenStream> = Variants
		.iter()
		.chain(Mark_Variants.iter())
		.map(|Each| quote! { Event::#Each })
		.collect();

	let Strings: Vec<Token_Literal> = Packed
		.Pool
		.iter()
		.map(|Each| Token_Literal::string(Each))
		.collect();

	let Pool = quote! { const STRINGS:&[&'static str] = &[ #(#Strings),* ]; };

	let Columns: Vec<TokenStream> = vec![
		Column("EVENT_ID", &Packed.Event_ID),
		Column("EVENT_STATIC", &Static_Order),
		Column("EVENT_VARIANT", &Packed.Event_Variant),
		Column("EVENT_KIND", &Packed.Event_Kind),
		Column("EVENT_SEVERITY", &Packed.Event_Severity),
		Column("EVENT_PRIVACY", &Packed.Event_Privacy),
		Column("EVENT_OTEL", &Packed.Event_OTel),
		Column("EVENT_ONEDS", &Packed.Event_OneDS),
		Column("EVENT_PROP_START", &Packed.Event_Prop_Start),
		Column("PROP_KEY", &Packed.Prop_Key),
		Column("PROP_TYPE", &Packed.Prop_Type),
		Column("PROP_REQUIRED", &Packed.Prop_Required),
		Column("PROP_PRIVACY", &Packed.Prop_Privacy),
		Column("PROP_OTEL", &Packed.Prop_OTel),
		Column("PROP_ONEDS", &Packed.Prop_OneDS),
	];

	let mut SeenKeys: Vec<&'static str> = Vec::new();

	let mut Key_Consts: Vec<(String, &'static str)> = Vec::new();

	for Each in EVENTS {
		for Prop in Each.Properties {
			if !SeenKeys.contains(&Prop.Key) {
				SeenKeys.push(Prop.Key);

				Key_Consts.push((KeyVariant::Fn(Prop.Key), Prop.Key));
			}
		}
	}

	for ID in MARKS {
		for Prop in MarkProperties::Fn(ID) {
			if !SeenKeys.contains(&Prop.Key) {
				SeenKeys.push(Prop.Key);

				Key_Consts.push((KeyVariant::Fn(Prop.Key), Prop.Key));
			}
		}
	}

	Key_Consts.sort_by(|A, B| A.0.cmp(&B.0));

	let mut SeenAttrs: Vec<&'static str> = Vec::new();

	let mut Attr_Consts: Vec<(String, &'static str)> = Vec::new();

	for Each in EVENTS {
		for Prop in Each.Properties {
			if !SeenAttrs.contains(&Prop.OTelAttribute) {
				SeenAttrs.push(Prop.OTelAttribute);

				Attr_Consts
					.push((KeyVariant::Fn(Prop.OTelAttribute), Prop.OTelAttribute));
			}
		}
	}

	for ID in MARKS {
		for Prop in MarkProperties::Fn(ID) {
			if !SeenAttrs.contains(&Prop.OTelAttribute) {
				SeenAttrs.push(Prop.OTelAttribute);

				Attr_Consts
					.push((KeyVariant::Fn(Prop.OTelAttribute), Prop.OTelAttribute));
			}
		}
	}

	Attr_Consts.sort_by(|A, B| A.0.cmp(&B.0));

	let mut SeenOneDS: Vec<&'static str> = Vec::new();

	let mut OneDS_Consts: Vec<(String, &'static str)> = Vec::new();

	for Each in EVENTS {
		for Prop in Each.Properties {
			if !SeenOneDS.contains(&Prop.OneDSKey) {
				SeenOneDS.push(Prop.OneDSKey);

				OneDS_Consts
					.push((KeyVariant::Fn(Prop.OneDSKey), Prop.OneDSKey));
			}
		}
	}

	for ID in MARKS {
		for Prop in MarkProperties::Fn(ID) {
			if !SeenOneDS.contains(&Prop.OneDSKey) {
				SeenOneDS.push(Prop.OneDSKey);

				OneDS_Consts
					.push((KeyVariant::Fn(Prop.OneDSKey), Prop.OneDSKey));
			}
		}
	}

	OneDS_Consts.sort_by(|A, B| A.0.cmp(&B.0));

	let Key_Items: Vec<TokenStream> = Key_Consts
		.iter()
		.map(|(Const, Key)| Const_Item(Const.as_str(), Key))
		.collect();

	let Attr_Items: Vec<TokenStream> = Attr_Consts
		.iter()
		.map(|(Const, Attr)| Const_Item(Const.as_str(), Attr))
		.collect();

	let OneDS_Items: Vec<TokenStream> = OneDS_Consts
		.iter()
		.map(|(Const, Key)| Const_Item(Const.as_str(), Key))
		.collect();

	let Version = Quoted(VERSION);

	let Digest_Text = Digest::Fn();

	let Digest_Literal = Quoted(&Digest_Text);

	let First = Variants[0].clone();

	let Resolve_Arms: Vec<TokenStream> = EVENTS
		.iter()
		.filter(|Each| Each.ID.contains('{'))
		.map(|Each| {
			let Variant = Each.Variant;

			let Ident = Ident::new(Each.Variant, Span::call_site());

			quote! { #Variant => Some(Event::#Ident) }
		})
		.collect();

	let Tokens = quote! {
		/// Schema version authored in `Telemetry::Schema`.
		pub const SCHEMA_VERSION:&str = #Version;

		/// FNV-1a 64-bit digest of the authored schema rows.
		pub const SCHEMA_DIGEST:&str = #Digest_Literal;

		/// Owner of the authored rows.
		pub const SCHEMA_OWNER:&str = "Common::Telemetry::Schema";

		#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
		pub enum Event {
			#(#Enum_Variants),*
		}

		impl Event {
			/// Every generated event in authored order.
			pub const ALL:&'static [Event] = &[ #(#All_Rows),* ];

			/// Stable wire event id (templates keep their `{tier}` or `{command}` placeholder).
			pub fn ID(self) -> &'static str {
				STRINGS[EVENT_ID[self as usize] as usize]
			}

			/// Generated Rust/TS variant name.
			pub fn Variant(self) -> &'static str {
				STRINGS[EVENT_VARIANT[self as usize] as usize]
			}

			/// Emitted record kind.
			pub fn Kind(self) -> crate::Telemetry::Schema::Vocabulary::EventKind::Enum {
				Kind_Of(EVENT_KIND[self as usize])
			}

			/// Authored severity class.
			pub fn Severity(self) -> crate::Telemetry::Schema::Vocabulary::Severity::Enum {
				Severity_Of(EVENT_SEVERITY[self as usize])
			}

			/// Authored privacy class.
			pub fn Privacy(self) -> crate::Telemetry::Schema::Vocabulary::Privacy::Enum {
				Privacy_Of(EVENT_PRIVACY[self as usize])
			}

			/// OTel span name projected from the row.
			pub fn OTelName(self) -> &'static str {
				STRINGS[EVENT_OTEL[self as usize] as usize]
			}

			/// 1DS event name projected from the row.
			pub fn OneDSName(self) -> &'static str {
				STRINGS[EVENT_ONEDS[self as usize] as usize]
			}

			/// Declared typed properties for the row.
			pub fn Properties(self) -> &'static [crate::Telemetry::Schema::Row::Property::Struct] {
				let Index = self as usize;
				let Start = EVENT_PROP_START[Index] as usize;
				let End = EVENT_PROP_START[Index + 1] as usize;
				&PROPERTIES[Start..End]
			}

			/// Resolve one exact static wire id; templated ids use `Resolve`.
			pub fn From_Str(ID:&str) -> Option<Event> {
				let mut Low = 0usize;
				let mut High = EVENT_STATIC.len();
				while Low < High {
					let Middle = (Low + High) / 2;
					let Index = EVENT_STATIC[Middle] as usize;
					let Wire = STRINGS[EVENT_ID[Index] as usize];
					if Wire == ID {
						return Some(Self::ALL[Index]);
					}
					if Wire < ID {
						Low = Middle + 1;
					} else {
						High = Middle;
					}
				}
				None
			}

			/// Resolve a static or templated wire id to its authored row.
			pub fn Resolve(ID:&str) -> Option<Event> {
				if let Some(Found) = Self::From_Str(ID) {
					return Some(Found);
				}
				let Row = crate::Telemetry::Schema::Lookup::Event::Fn(ID)?;
				match Row.Variant {
					#(#Resolve_Arms),*,
					_ => None,
				}
			}

			/// Validate a property set against this row; unknown, missing required and mistyped values are refused.
			pub fn Validate_Properties(self, Properties:&[(&str, &str)]) -> Result<(), crate::Telemetry::Schema::Vocabulary::Refusal::Enum> {
				crate::Telemetry::Schema::Validate::Properties::Fn(self.Properties(), Properties)
			}
		}

		#Pool

		#(#Columns)*

		const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {
			Pool[Column[Index] as usize]
		}

		const fn Kind_Of(Code:u16) -> crate::Telemetry::Schema::Vocabulary::EventKind::Enum {
			match Code {
				0 => crate::Telemetry::Schema::Vocabulary::EventKind::Enum::Span,
				1 => crate::Telemetry::Schema::Vocabulary::EventKind::Enum::Event,
				_ => crate::Telemetry::Schema::Vocabulary::EventKind::Enum::Mark,
			}
		}

		const fn Severity_Of(Code:u16) -> crate::Telemetry::Schema::Vocabulary::Severity::Enum {
			match Code {
				0 => crate::Telemetry::Schema::Vocabulary::Severity::Enum::Debug,
				1 => crate::Telemetry::Schema::Vocabulary::Severity::Enum::Info,
				2 => crate::Telemetry::Schema::Vocabulary::Severity::Enum::Warn,
				_ => crate::Telemetry::Schema::Vocabulary::Severity::Enum::Error,
			}
		}

		const fn Privacy_Of(Code:u16) -> crate::Telemetry::Schema::Vocabulary::Privacy::Enum {
			match Code {
				0 => crate::Telemetry::Schema::Vocabulary::Privacy::Enum::Public,
				1 => crate::Telemetry::Schema::Vocabulary::Privacy::Enum::Operational,
				2 => crate::Telemetry::Schema::Vocabulary::Privacy::Enum::Identifier,
				_ => crate::Telemetry::Schema::Vocabulary::Privacy::Enum::Sensitive,
			}
		}

		const fn Property_Type_Of(Code:u16) -> crate::Telemetry::Schema::Vocabulary::PropertyType::Enum {
			match Code {
				0 => crate::Telemetry::Schema::Vocabulary::PropertyType::Enum::String,
				1 => crate::Telemetry::Schema::Vocabulary::PropertyType::Enum::Integer,
				_ => crate::Telemetry::Schema::Vocabulary::PropertyType::Enum::Boolean,
			}
		}

		const fn Build_Properties() -> [crate::Telemetry::Schema::Row::Property::Struct; #Property_Count] {
			let mut Rows:[crate::Telemetry::Schema::Row::Property::Struct; #Property_Count] = [crate::Telemetry::Schema::Row::Property::Struct {
				Key:"",
				Type:crate::Telemetry::Schema::Vocabulary::PropertyType::Enum::String,
				Required:false,
				Privacy:crate::Telemetry::Schema::Vocabulary::Privacy::Enum::Public,
				OTelAttribute:"",
				OneDSKey:"",
			}; #Property_Count];
			let mut Index = 0usize;
			while Index < #Property_Count {
				Rows[Index] = crate::Telemetry::Schema::Row::Property::Struct {
					Key:Text(STRINGS, PROP_KEY, Index),
					Type:Property_Type_Of(PROP_TYPE[Index]),
					Required:PROP_REQUIRED[Index] != 0,
					Privacy:Privacy_Of(PROP_PRIVACY[Index]),
					OTelAttribute:Text(STRINGS, PROP_OTEL, Index),
					OneDSKey:Text(STRINGS, PROP_ONEDS, Index),
				};
				Index += 1;
			}
			Rows
		}

		const PROPERTIES:&[crate::Telemetry::Schema::Row::Property::Struct] = &Build_Properties();

		/// Generated property-key constants; pass these instead of hand strings.
		pub mod Keys {
			#(#Key_Items)*
		}

		/// Generated OTel attribute-name constants; pass these instead of hand strings.
		pub mod OTelAttributes {
			#(#Attr_Items)*
		}

		/// Generated 1DS property-key constants; pass these instead of hand strings.
		pub mod OneDSKeys {
			#(#OneDS_Items)*
		}

		/// One row of the generated OTel / 1DS mapping table.
		#[derive(Clone, Copy, Debug)]
		pub struct Mapping {
			pub Event:Event,
			pub Kind:&'static str,
			pub Severity:&'static str,
			pub Privacy:&'static str,
			pub OTelName:&'static str,
			pub OneDSName:&'static str,
			pub OTelAttributes:&'static [(&'static str, &'static str)],
			pub OneDSKeys:&'static [(&'static str, &'static str)],
		}

		const fn Build_Pairs(Left:&[u16], Right:&[u16]) -> [(&'static str, &'static str); #Property_Count] {
			let mut Out:[(&'static str, &'static str); #Property_Count] = [("", ""); #Property_Count];
			let mut Index = 0usize;
			while Index < #Property_Count {
				Out[Index] = (Text(STRINGS, Left, Index), Text(STRINGS, Right, Index));
				Index += 1;
			}
			Out
		}

		const OTEL_PAIRS:&[(&'static str, &'static str)] = &Build_Pairs(PROP_KEY, PROP_OTEL);

		const ONEDS_PAIRS:&[(&'static str, &'static str)] = &Build_Pairs(PROP_KEY, PROP_ONEDS);

		const fn Kind_Word(Code:u16) -> &'static str {
			match Code {
				0 => "span",
				1 => "event",
				_ => "mark",
			}
		}

		const fn Severity_Word(Code:u16) -> &'static str {
			match Code {
				0 => "debug",
				1 => "info",
				2 => "warn",
				_ => "error",
			}
		}

		const fn Privacy_Word(Code:u16) -> &'static str {
			match Code {
				0 => "public",
				1 => "operational",
				2 => "identifier",
				_ => "sensitive",
			}
		}

		const fn Build_Mappings() -> [Mapping; #Event_Count] {
			let mut Rows:[Mapping; #Event_Count] = [Mapping { Event:Event::#First, Kind:"", Severity:"", Privacy:"", OTelName:"", OneDSName:"", OTelAttributes:&[], OneDSKeys:&[] }; #Event_Count];
			let mut Index = 0usize;
			while Index < #Event_Count {
				let Start = EVENT_PROP_START[Index] as usize;
				let End = EVENT_PROP_START[Index + 1] as usize;
				Rows[Index] = Mapping {
					Event:Event::ALL[Index],
					Kind:Kind_Word(EVENT_KIND[Index]),
					Severity:Severity_Word(EVENT_SEVERITY[Index]),
					Privacy:Privacy_Word(EVENT_PRIVACY[Index]),
					OTelName:Text(STRINGS, EVENT_OTEL, Index),
					OneDSName:Text(STRINGS, EVENT_ONEDS, Index),
					OTelAttributes:OTEL_PAIRS.split_at(Start).1.split_at(End - Start).0,
					OneDSKeys:ONEDS_PAIRS.split_at(Start).1.split_at(End - Start).0,
				};
				Index += 1;
			}
			Rows
		}

		/// Closed OTel and 1DS mapping table for every generated event.
		pub const MAPPINGS:&[Mapping] = &Build_Mappings();

		/// OTel span name for a session-start event of one tier.
		pub fn SessionStartName(Tier:&str) -> String {
			crate::Telemetry::Schema::Name::SessionStart::Fn(Tier)
		}

		/// OTel span name for an error event of one tier.
		pub fn ErrorName(Tier:&str) -> String {
			crate::Telemetry::Schema::Name::Error::Fn(Tier)
		}

		/// OTel span name for one Mountain IPC invocation outcome.
		pub fn IPCSpanName(Command:&str, Error:bool) -> String {
			crate::Telemetry::Schema::Name::IPCSpan::Fn(Command, Error)
		}

		/// Validate one wire event id and its properties against the schema.
		pub fn Validate_Event(ID:&str, Properties:&[(&str, &str)]) -> Result<(), crate::Telemetry::Schema::Vocabulary::Refusal::Enum> {
			crate::Telemetry::Schema::Validate::Event::Fn(ID, Properties)
		}
	};

	let Header = format!(
		"// @generated by Common::Telemetry::Schema from Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs; do not edit.\n// Schema version {} digest {}.\n{Docs}\n\n",
		VERSION,
		Digest_Text
	);

	let Formatted = Hosted::Code::Try_Pretty::Fn(Tokens).map_err(|Why| {
		format!("Telemetry::Schema::Render::Rust: {Why}")
	})?;

	Ok(format!("{Header}{Formatted}"))
}

/// Authored module-doc block of the generated projection (comments only).
const Docs: &str = r#"//! # Common::Generated::TelemetrySchema: generated typed telemetry events, constants and OTel/1DS mapping tables
//!
//! ## Contract
//!
//! - `Event` is the closed enum generated from `Telemetry::Schema::Row::Event::Table::Const` and `Telemetry::Schema::Mark::Table::Const`.
//! - `ID`, `OTelName`, `OneDSName`, `Severity`, `Privacy`, `Kind` and `Properties` project each authored row.
//! - `From_Str` and `Resolve` map wire ids back to the closed enum; `From_Str` binary-searches the sorted static-id index `EVENT_STATIC`, and `Validate_Properties` rejects unknown properties, missing required properties and mistyped values.
//! - `Keys`, `OTelAttributes` and `OneDSKeys` are the generated constants consumers pass instead of hand strings.
//!
//! ## Limits
//!
//! - Generated: edit the schema in `Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs` and rebuild Common."#;

/// Parse one quoted Rust string literal through the canonical Hosted literal owner.
fn Quoted(Text: &str) -> TokenStream {
	Hosted::Code::Literal::Fn(Text)
		.parse()
		.expect("Hosted::Code::Literal::Fn returns one quoted Rust literal")
}

/// One packed `u16` column declaration from row-order indices.
fn Column(Name: &str, Values: &[u16]) -> TokenStream {
	let Name = Ident::new(Name, Span::call_site());

	let Values: Vec<Token_Literal> = Values
		.iter()
		.map(|Each| Token_Literal::u16_unsuffixed(*Each))
		.collect();

	quote! { const #Name:&[u16] = &[ #(#Values),* ]; }
}

/// One generated string constant for the Keys/OTelAttributes/OneDSKeys modules.
fn Const_Item(Name: &str, Value: &str) -> TokenStream {
	let Name = Ident::new(Name, Span::call_site());

	let Value = Quoted(Value);

	quote! { pub const #Name:&str = #Value; }
}

use proc_macro2::{Ident, Literal as Token_Literal, Span, TokenStream};

use quote::quote;

use super::{
	super::{
		Identity::Version::Const as VERSION,
		Mark::{Properties as MarkProperties, Table::Const as MARKS},
		Name::{KeyVariant, MarkVariant},
		Provenance::Digest,
		Row::Event::Table::Const as EVENTS,
	},
	Pack,
};
