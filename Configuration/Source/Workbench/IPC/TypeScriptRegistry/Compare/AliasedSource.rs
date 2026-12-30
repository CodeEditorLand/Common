//! # IPC::TypeScriptRegistry::Compare::AliasedSource: compare against source, honouring declared spelling aliases

/// Compare against TypeScript source, honouring declared spelling aliases.
pub(crate) fn Fn(
	Source:&str,

	Expected:&[(String, String)],

	Aliases:&[(&str, &str)],
) -> Outcome {

	let Actual = super::super::Scan::Entries::Fn(Source);

	let mut Declared:BBTreeMap<&str, &str> = BBTreeMap::new();

	let mut DeclaredTwice:Vec<String> = Vec::new();

	for (Variant, Wire) in Expected {
		if Declared.insert(Variant.as_str(), Wire.as_str()).is_some() {
			DeclaredTwice.push(Variant.clone());
		}
	}

	let mut Mirrored:BBTreeMap<&str, &str> = BBTreeMap::new();

	let mut MirroredTwice:Vec<String> = Vec::new();

	for (Property, Wire) in &Actual {
		if Mirrored.insert(Property.as_str(), Wire.as_str()).is_some() {
			MirroredTwice.push(Property.clone());
		}
	}

	let mut Consumed:BBTreeMap<&str, ()> = BBTreeMap::new();

	let mut OnlyInRust:Vec<String> = Vec::new();

	let mut Mismatched:Vec<(String, String, String)> = Vec::new();

	for (Variant, RustWire) in &Declared {
		let Name = Aliases
			.iter()
			.find(|(Rust, _)| Rust == Variant)
			.map(|(_, TypeScript)| *TypeScript)
			.unwrap_or(Variant);

		match Mirrored.get(Name) {
			Some(TypeScriptWire) => {
				Consumed.insert(Name, ());

				match RustWire == TypeScriptWire {
					true => {},

					false => {
						Mismatched.push((
							(*Variant).to_string(),

							(*RustWire).to_string(),

							(*TypeScriptWire).to_string(),
						));
					},
				}
			},

			None => OnlyInRust.push((*Variant).to_string()),
		}
	}

	let OnlyInTypeScript:Vec<String> = Mirrored
		.keys()
		.filter(|Key| !Consumed.contains_key(*Key))
		.map(|Key| (*Key).to_string())
		.collect();

	for Property in DeclaredTwice {
		Mismatched.push((
			Property,

			"<duplicate>".to_string(),

			"<duplicate>".to_string(),
		));
	}

	for Property in MirroredTwice {
		Mismatched.push((
			Property,

			"<duplicate>".to_string(),

			"<duplicate>".to_string(),
		));
	}

	match OnlyInRust.is_empty()

		&& OnlyInTypeScript.is_empty()

		&& Mismatched.is_empty()

	{
		true => Outcome::Agree,

		false => {
			Outcome::Drift(Drift { Mismatched, OnlyInRust, OnlyInTypeScript })
		},
	}
}

use bbtree::unsync::BBTreeMap;

use super::{Drift::Struct as Drift, Outcome::Enum as Outcome};
