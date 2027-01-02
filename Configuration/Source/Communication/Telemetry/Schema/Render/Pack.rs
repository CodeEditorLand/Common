//! # Telemetry::Schema::Render::Pack: pack the authored events, marks and properties into one string pool and parallel columns

/// Pack the authored events, marks and properties into one string pool and
/// parallel `u16` columns.
pub(super) fn Fn() -> Packed {
	let mut Packed = Packed {
		Pool: Vec::new(),

		Event_ID: Vec::new(),

		Event_Variant: Vec::new(),

		Event_Kind: Vec::new(),

		Event_Severity: Vec::new(),

		Event_Privacy: Vec::new(),

		Event_OTel: Vec::new(),

		Event_OneDS: Vec::new(),

		Event_Prop_Start: Vec::new(),

		Prop_Key: Vec::new(),

		Prop_Type: Vec::new(),

		Prop_Required: Vec::new(),

		Prop_Privacy: Vec::new(),

		Prop_OTel: Vec::new(),

		Prop_OneDS: Vec::new(),

		Event_Count: 0,

		Property_Count: 0,
	};

	let Marks: Vec<Event> = MARKS.iter().map(|ID| MarkRow::Fn(ID)).collect();

	for (Offset, Each) in EVENTS.iter().chain(Marks.iter()).enumerate() {
		let Is_Mark = Offset >= EVENTS.len();

		let ID = Intern::Fn(&mut Packed.Pool, Each.ID);

		Packed.Event_ID.push(ID);

		let Variant_Text = if Is_Mark {
			MarkVariant::Fn(Each.ID)
		} else {
			Each.Variant.to_string()
		};

		let Variant = Intern::Fn(&mut Packed.Pool, &Variant_Text);

		Packed.Event_Variant.push(Variant);

		Packed.Event_Kind.push(match Each.Kind {
			EventKind::Span => 0,

			EventKind::Event => 1,

			EventKind::Mark => 2,
		});

		Packed.Event_Severity.push(match Each.Severity {
			Severity::Debug => 0,

			Severity::Info => 1,

			Severity::Warn => 2,

			Severity::Error => 3,
		});

		Packed.Event_Privacy.push(match Each.Privacy {
			Privacy::Public => 0,

			Privacy::Operational => 1,

			Privacy::Identifier => 2,

			Privacy::Sensitive => 3,
		});

		let OTel = Intern::Fn(&mut Packed.Pool, Each.OTelName);

		Packed.Event_OTel.push(OTel);

		let OneDS = Intern::Fn(&mut Packed.Pool, Each.OneDSName);

		Packed.Event_OneDS.push(OneDS);

		Packed.Event_Prop_Start.push(Packed.Prop_Key.len() as u16);

		let Properties =
			if Is_Mark { MarkProperties::Fn(Each.ID) } else { Each.Properties };

		for Prop in Properties {
			let Key = Intern::Fn(&mut Packed.Pool, Prop.Key);

			Packed.Prop_Key.push(Key);

			Packed.Prop_Type.push(match Prop.Type {
				PropertyType::String => 0,

				PropertyType::Integer => 1,

				PropertyType::Boolean => 2,
			});

			Packed.Prop_Required.push(if Prop.Required { 1 } else { 0 });

			Packed.Prop_Privacy.push(match Prop.Privacy {
				Privacy::Public => 0,

				Privacy::Operational => 1,

				Privacy::Identifier => 2,

				Privacy::Sensitive => 3,
			});

			let OTelAttribute = Intern::Fn(&mut Packed.Pool, Prop.OTelAttribute);

			Packed.Prop_OTel.push(OTelAttribute);

			let OneDSKey = Intern::Fn(&mut Packed.Pool, Prop.OneDSKey);

			Packed.Prop_OneDS.push(OneDSKey);
		}
	}

	Packed.Event_Prop_Start.push(Packed.Prop_Key.len() as u16);

	Packed.Event_Count = Packed.Event_ID.len();

	Packed.Property_Count = Packed.Prop_Key.len();

	Packed
}

use super::Intern;
use super::MarkRow;
use super::Packed::Struct as Packed;
use super::super::Mark::Properties as MarkProperties;
use super::super::Mark::Table::Const as MARKS;
use super::super::Name::MarkVariant;
use super::super::Row::Event::Struct as Event;
use super::super::Row::Event::Table::Const as EVENTS;
use super::super::Vocabulary::EventKind::Enum as EventKind;
use super::super::Vocabulary::Privacy::Enum as Privacy;
use super::super::Vocabulary::PropertyType::Enum as PropertyType;
use super::super::Vocabulary::Severity::Enum as Severity;
