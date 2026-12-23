//! # Transport::Manifest::Validate: manifest row validation
//!
//! ## Contract
//!
//! - `Entry::Validate() -> Result<(), String>`: refuses an empty or
//!   whitespace-bearing `ID`, a malformed `Shape`/`Proxy`/`Handler`/
//!   `EffectClaim`/`ChannelId`, an inconsistent `Cancellation`, a `Wire`/`Kind`
//!   direction mismatch, a `ChannelCall`/`ChannelEvent` without a `ChannelId`,
//!   a concrete `Wire` missing from `Transports`, `Wire::None` with a non-empty
//!   `Transports`, `Wire::None` inside `Transports` and duplicate transports
//!   (mechanism: `Result`).
//! - `Channel::Validate() -> Result<(), String>`: refuses an empty or
//!   whitespace-bearing `ID`, `Wire::None`, a malformed optional
//!   `Proxy`/`Handler`, an inconsistent `Cancellation`/`Backpressure`/
//!   `Reconnect`, and a `Kind`/`Methods`/`Events` mismatch (`Call` has methods
//!   only, `Event` has events only, `Duplex` has both; names are non-empty,
//!   unique and whitespace-free).
//! - `Entries(&[Entry])`, `Channels(&[Channel])` and `Manifest(&[Entry],
//!   &[Channel])`: validate every row, refuse duplicate entry ids, duplicate
//!   channel ids, duplicate non-zero numeric channel ids and an entry
//!   `ChannelId` that resolves to no `Channel` row.
//! - `MUST NOT` accept a malformed row: every refusal above returns `Err`
//!   naming the offending row (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Checks declaration consistency only; it does not read generated tables,
//!   Rest/Water facts or source files, and does not prove that a handler, proxy
//!   or effect claim exists in its owning table.
//! - Identifiers are checked for emptiness and whitespace/control characters,
//!   not for a per-kind grammar: a method may contain `$`, a wire may contain
//!   `:`/`/`, and neither spelling is interpreted here.
//! - Numeric channel ids are unique only among non-zero ids; zero means "no
//!   numeric id" and may repeat.

use std::collections::{HashMap, HashSet};

use super::Entry::{
	Backpressure,
	BackpressureMode,
	Cancellation,
	Channel,
	ChannelKind,
	Direction,
	EffectClaimRef,
	Entry,
	HandlerRef,
	Kind,
	ProxyRef,
	Reconnect,
	ShapeRef,
	ShapeSource,
	Wire,
};

/// Refuse an empty identifier or one carrying whitespace/control characters.
fn CheckIdentifier(Label:&str, Value:&str) -> Result<(), String> {
	if Value.is_empty() {
		return Err(format!("{Label} cannot be empty"));
	}

	if Value.trim() != Value {
		return Err(format!(
			"{Label} cannot have leading or trailing whitespace: {Value}"
		));
	}

	if Value.chars().any(|Each| Each.is_whitespace() || Each.is_control()) {
		return Err(format!(
			"{Label} cannot contain whitespace or control characters: {Value}"
		));
	}

	Ok(())
}

/// Refuse duplicate names inside one method or event list.
fn CheckUnique(Label:&str, Row:&str, Names:&[String]) -> Result<(), String> {
	let mut Seen:HashSet<&str> = HashSet::new();

	for Name in Names {
		CheckIdentifier(Label, Name)?;

		if !Seen.insert(Name.as_str()) {
			return Err(format!("{Row}: duplicate {Label}: {Name}"));
		}
	}

	Ok(())
}

impl Entry {
	/// Validate this manifest row's own fields.
	///
	/// # Errors
	///
	/// Returns a message naming the offending field or row when the row is
	/// malformed; see the module contract for the complete rule list.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier("entry id", &self.ID)?;

		self.Shape.Validate()?;

		self.Handler.Validate()?;

		if let Some(Proxy) = &self.Proxy {
			Proxy.Validate()?;
		}

		if let Some(Claim) = &self.EffectClaim {
			Claim.Validate()?;
		}

		if let Some(ChannelId) = &self.ChannelId {
			CheckIdentifier("channel id", ChannelId.AsStr())?;
		}

		self.Cancellation.Validate()?;

		self.ValidateTransports()?;

		self.ValidateDirection()?;

		Ok(())
	}

	/// The primary `Wire` and the `Transports` list must agree.
	fn ValidateTransports(&self) -> Result<(), String> {
		if self.Wire == Wire::None {
			if !self.Transports.is_empty() {
				return Err(format!(
					"entry {}: Wire=None requires an empty Transports list",
					self.ID
				));
			}

			return Ok(());
		}

		if self.Transports.is_empty() {
			return Err(format!(
				"entry {}: concrete Wire {} requires at least one Transport",
				self.ID, self.Wire
			));
		}

		if !self.Transports.contains(&self.Wire) {
			return Err(format!(
				"entry {}: Transports must contain the primary Wire {}",
				self.ID, self.Wire
			));
		}

		let mut Seen:HashSet<Wire> = HashSet::new();

		for Transport in &self.Transports {
			if *Transport == Wire::None {
				return Err(format!(
					"entry {}: Transports cannot contain Wire::None",
					self.ID
				));
			}

			if !Seen.insert(*Transport) {
				return Err(format!(
					"entry {}: duplicate transport {}",
					self.ID, Transport
				));
			}
		}

		Ok(())
	}

	/// `Kind` and `Direction` (and `ChannelId` for channel rows) must agree.
	fn ValidateDirection(&self) -> Result<(), String> {
		match self.Kind {
			Kind::Request | Kind::Notification => {
				if self.Direction != Direction::ClientToHost {
					return Err(format!(
						"entry {}: {:?} must flow ClientToHost, got {:?}",
						self.ID, self.Kind, self.Direction
					));
				}
			},

			Kind::Event => {
				if self.Direction != Direction::HostToClient {
					return Err(format!(
						"entry {}: Event must flow HostToClient, got {:?}",
						self.ID, self.Direction
					));
				}
			},

			Kind::ChannelCall => {
				if !matches!(
					self.Direction,
					Direction::ClientToHost | Direction::Bidirectional
				) {
					return Err(format!(
						"entry {}: ChannelCall must flow ClientToHost or \
						 Bidirectional, got {:?}",
						self.ID, self.Direction
					));
				}

				if self.ChannelId.is_none() {
					return Err(format!(
						"entry {}: ChannelCall requires a ChannelId",
						self.ID
					));
				}
			},

			Kind::ChannelEvent => {
				if !matches!(
					self.Direction,
					Direction::HostToClient | Direction::Bidirectional
				) {
					return Err(format!(
						"entry {}: ChannelEvent must flow HostToClient or \
						 Bidirectional, got {:?}",
						self.ID, self.Direction
					));
				}

				if self.ChannelId.is_none() {
					return Err(format!(
						"entry {}: ChannelEvent requires a ChannelId",
						self.ID
					));
				}
			},
		}

		Ok(())
	}
}

impl ShapeRef {
	/// Validate the shape reference: `Source = None` carries no name or schema
	/// id; any other source names the shape and, when present, its schema id.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Source == ShapeSource::None {
			if !self.Name.is_empty() || !self.SchemaId.is_empty() {
				return Err(
					"shape with Source=None must have an empty Name and SchemaId"
						.to_string(),
				);
			}

			return Ok(());
		}

		CheckIdentifier("shape name", &self.Name)?;

		if !self.SchemaId.is_empty() {
			CheckIdentifier("shape schema id", &self.SchemaId)?;
		}

		Ok(())
	}
}

impl ProxyRef {
	/// Validate the proxy reference: non-empty id and interface.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier("proxy id", &self.ID)?;

		CheckIdentifier("proxy interface", &self.Interface)?;

		Ok(())
	}
}

impl HandlerRef {
	/// Validate the handler reference: non-empty wire, module and function.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier("handler wire", &self.Wire)?;

		CheckIdentifier("handler module", &self.Module)?;

		CheckIdentifier("handler function", &self.Function)?;

		Ok(())
	}
}

impl EffectClaimRef {
	/// Validate the effect-claim reference: non-empty domain and method.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier("effect claim domain", &self.Domain)?;

		CheckIdentifier("effect claim method", &self.Method)?;

		Ok(())
	}
}

impl Cancellation {
	/// Validate the cancellation policy: a supported row names its cancel
	/// method; an unsupported row carries no method.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Supported {
			CheckIdentifier("cancellation method", &self.Method)?;
		} else if !self.Method.is_empty() {
			return Err(
				"cancellation is not supported but names a Method".to_string()
			);
		}

		Ok(())
	}
}

impl Backpressure {
	/// Validate the backpressure policy: `None` has capacity zero; every
	/// buffering mode has a non-zero capacity.
	pub fn Validate(&self) -> Result<(), String> {
		match self.Mode {
			BackpressureMode::None => {
				if self.Capacity != 0 {
					return Err(format!(
						"backpressure mode None requires Capacity 0, got {}",
						self.Capacity
					));
				}
			},

			_ => {
				if self.Capacity == 0 {
					return Err(format!(
						"backpressure mode {:?} requires a non-zero Capacity",
						self.Mode
					));
				}
			},
		}

		Ok(())
	}
}

impl Reconnect {
	/// Validate the reconnect policy: enabled rows have attempts and delay;
	/// disabled rows have neither.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Enabled {
			if self.MaxAttempts == 0 {
				return Err(
					"reconnect enabled requires MaxAttempts greater than zero"
						.to_string(),
				);
			}

			if self.DelayMilliseconds == 0 {
				return Err(
					"reconnect enabled requires DelayMilliseconds greater than \
					 zero"
					.to_string(),
				);
			}
		} else if self.MaxAttempts != 0 || self.DelayMilliseconds != 0 {
			return Err("reconnect disabled requires MaxAttempts 0 and \
				 DelayMilliseconds 0"
				.to_string());
		}

		Ok(())
	}
}

impl Channel {
	/// Validate this channel row's own fields.
	///
	/// # Errors
	///
	/// Returns a message naming the offending field or row when the row is
	/// malformed; see the module contract for the complete rule list.
	pub fn Validate(&self) -> Result<(), String> {
		CheckIdentifier("channel id", self.ID.AsStr())?;

		if self.Wire == Wire::None {
			return Err(format!("channel {}: Wire cannot be None", self.ID));
		}

		if let Some(Proxy) = &self.Proxy {
			Proxy.Validate()?;
		}

		if let Some(Handler) = &self.Handler {
			Handler.Validate()?;
		}

		self.Cancellation.Validate()?;

		self.Backpressure.Validate()?;

		self.Reconnect.Validate()?;

		self.ValidateMethodsAndEvents()?;

		Ok(())
	}

	/// `Kind` and the method/event lists must agree.
	fn ValidateMethodsAndEvents(&self) -> Result<(), String> {
		match self.Kind {
			ChannelKind::Call => {
				if self.Methods.is_empty() {
					return Err(format!(
						"channel {}: Call requires at least one Method",
						self.ID
					));
				}

				if !self.Events.is_empty() {
					return Err(format!(
						"channel {}: Call cannot declare Events",
						self.ID
					));
				}
			},

			ChannelKind::Event => {
				if self.Events.is_empty() {
					return Err(format!(
						"channel {}: Event requires at least one Event",
						self.ID
					));
				}

				if !self.Methods.is_empty() {
					return Err(format!(
						"channel {}: Event cannot declare Methods",
						self.ID
					));
				}
			},

			ChannelKind::Duplex => {
				if self.Methods.is_empty() {
					return Err(format!(
						"channel {}: Duplex requires at least one Method",
						self.ID
					));
				}

				if self.Events.is_empty() {
					return Err(format!(
						"channel {}: Duplex requires at least one Event",
						self.ID
					));
				}
			},
		}

		let Row = format!("channel {}", self.ID);

		CheckUnique("method", &Row, &self.Methods)?;

		CheckUnique("event", &Row, &self.Events)?;

		Ok(())
	}
}

/// Validate a collection of entries: each row, then unique entry ids.
pub fn Entries(Entries:&[Entry]) -> Result<(), String> {
	let mut Seen:HashSet<&str> = HashSet::new();

	for Entry in Entries {
		Entry.Validate()?;

		if !Seen.insert(Entry.ID.as_str()) {
			return Err(format!("duplicate entry id: {}", Entry.ID));
		}
	}

	Ok(())
}

/// Validate a collection of channels: each row, unique channel ids and unique
/// non-zero numeric channel ids.
pub fn Channels(Channels:&[Channel]) -> Result<(), String> {
	let mut Seen:HashSet<&str> = HashSet::new();

	let mut Numeric:HashMap<u32, &str> = HashMap::new();

	for Channel in Channels {
		Channel.Validate()?;

		if !Seen.insert(Channel.ID.AsStr()) {
			return Err(format!("duplicate channel id: {}", Channel.ID));
		}

		if Channel.NumericId != 0 {
			if let Some(Other) =
				Numeric.insert(Channel.NumericId, Channel.ID.AsStr())
			{
				return Err(format!(
					"duplicate numeric channel id {}: {} and {}",
					Channel.NumericId, Other, Channel.ID
				));
			}
		}
	}

	Ok(())
}

/// Validate the complete manifest: every entry and channel row, unique ids,
/// and every entry `ChannelId` resolving to a channel row.
pub fn Manifest(Entries:&[Entry], Channels:&[Channel]) -> Result<(), String> {
	super::Validate::Entries(Entries)?;

	super::Validate::Channels(Channels)?;

	let Known:HashSet<&str> =
		Channels.iter().map(|Each| Each.ID.AsStr()).collect();

	for Entry in Entries {
		if let Some(ChannelId) = &Entry.ChannelId {
			if !Known.contains(ChannelId.AsStr()) {
				return Err(format!(
					"entry {}: ChannelId {} does not resolve to a Channel",
					Entry.ID, ChannelId
				));
			}
		}
	}

	Ok(())
}
