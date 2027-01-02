//! # Surface::Runtime: the one generic Surface<P> / Bridge<P> factory and primitives
//!
//! ## Contract
//!
//! - `Surface<P: SurfacePattern>` is the single primitive: it owns the
//!   descriptor row, a `Hosted::Time::Scope::Scope`, the codec/router/owner-gate/
//!   effect-ledger/diagnostics identities and the generic operations
//!   `Describe`, `Validate`, `Route`, `Execute`, `Verify` and `Project`.
//! - `Bridge<P: CommunicationPattern>` is the communication specialization
//!   carrying `P::Transport` and delegating to the same `Surface<P>`.
//! - `Codec` is implemented by `JSONCodec` over `Hosted::Boundary`;
//!   `OwnerGate`, `Router`, `EffectLedger` and `Gate` are the shared generic
//!   traits every surface uses instead of per-pattern structs.
//! - No per-pattern bridge struct exists: a new pattern is a new marker
//!   implementing `SurfacePattern` plus descriptor rows.
//!
//! ## Limits
//!
//! - Transport, dispatch and persistence remain with the owning Elements and
//!   Hosted primitives; this module owns the generic contract and its in-memory
//!   gate/ledger defaults.

/// A typed boundary codec.
pub trait Codec {
	/// Input value type.
	type Input;

	/// Output value type.
	type Output;

	/// Encode one input to wire text.
	fn Encode(&self, Value: &Self::Input) -> Result<String, String>;

	/// Decode wire text into one output.
	fn Decode(&self, Text: &str) -> Result<Self::Output, String>;
}

/// JSON boundary codec over the shared `Hosted::Boundary` runtime.
#[derive(Debug, Clone, Copy, Default)]
pub struct JSONCodec;

impl Codec for JSONCodec {
	type Input = serde_json::Value;

	type Output = serde_json::Value;

	fn Encode(&self, Value: &Self::Input) -> Result<String, String> {
		Hosted::Boundary::Encode::Fn(Value, &Hosted::Boundary::Limit::Default())
			.map_err(|Why| Why.to_string())
	}

	fn Decode(&self, Text: &str) -> Result<Self::Output, String> {
		Hosted::Boundary::Decode::Fn(Text, &Hosted::Boundary::Limit::Default())
			.map_err(|Why| Why.to_string())
	}
}

/// Admits only operations whose descriptor owner matches the gate owner.
pub trait OwnerGate {
	/// Whether `Owner` may act through this surface.
	fn Admit(&self, Owner: &str) -> Result<(), String>;
}

/// A fixed single-owner gate built from a descriptor row's owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedOwnerGate {
	/// The one admitted owner.
	pub Owner: String,
}

impl OwnerGate for FixedOwnerGate {
	fn Admit(&self, Owner: &str) -> Result<(), String> {
		if Owner == self.Owner {
			Ok(())
		} else {
			Err(format!(
				"owner gate: `{Owner}` is not the descriptor owner `{}`",
				self.Owner
			))
		}
	}
}

/// Routes a descriptor row to its owning handler/route identity.
pub trait Router {
	/// The route identity for one descriptor row, or `None` when unrouted.
	fn Route(&self, Descriptor: &super::Descriptor::Struct) -> Option<String>;
}

/// Default descriptor router: `<Kind>/<Shape>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct DescriptorRouter;

impl Router for DescriptorRouter {
	fn Route(&self, Descriptor: &super::Descriptor::Struct) -> Option<String> {
		if Descriptor.Shape.is_empty() {
			None
		} else {
			Some(format!("{}/{}", Descriptor.Kind.As_Str(), Descriptor.Shape))
		}
	}
}

/// Records user-visible effects once and enforces the bounded ledger.
pub trait EffectLedger {
	/// Records one effect; refuses overflow past the bounded capacity.
	fn Record(&self, Effect: &str) -> Result<(), String>;

	/// Number of recorded effects.
	fn Count(&self) -> usize;
}

/// Bounded in-memory effect ledger default; production Elements install
/// the generated TypeScript `EffectLedger` / `EffectClaims` owner.
pub struct MemoryEffectLedger {
	Entries: Mutex<Vec<String>>,

	Limit: usize,
}

impl MemoryEffectLedger {
	/// Creates a bounded ledger with the given capacity.
	pub fn New(Limit: usize) -> Self {
		Self { Entries: Mutex::new(Vec::new()), Limit }
	}
}

impl EffectLedger for MemoryEffectLedger {
	fn Record(&self, Effect: &str) -> Result<(), String> {
		let mut Guard = match self.Entries.lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		if Guard.len() >= self.Limit {
			return Err(format!(
				"effect ledger: capacity {} exceeded",
				self.Limit
			));
		}

		Guard.push(Effect.to_string());

		Ok(())
	}

	fn Count(&self) -> usize {
		match self.Entries.lock() {
			Ok(Guard) => Guard.len(),

			Err(Poisoned) => Poisoned.into_inner().len(),
		}
	}
}

/// Checks one descriptor row before execution.
pub trait Gate {
	/// Refuses an invalid descriptor row.
	fn Check(
		&self,

		Descriptor: &super::Descriptor::Struct,
	) -> Result<(), String>;
}

/// Default gate over `Surface::Validate::Descriptor`.
#[derive(Debug, Clone, Copy, Default)]
pub struct DescriptorGate;

impl Gate for DescriptorGate {
	fn Check(
		&self,

		Descriptor: &super::Descriptor::Struct,
	) -> Result<(), String> {
		super::Validate::Descriptor(Descriptor)
	}
}

/// Bounded diagnostics owned by one surface.
#[derive(Debug, Default)]
pub struct Diagnostics {
	Records: Mutex<Vec<String>>,
}

impl Diagnostics {
	/// Records one bounded diagnostic line.
	pub fn Record(&self, Text: &str) {
		let mut Guard = match self.Records.lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		};

		if Guard.len() >= 256 {
			Guard.remove(0);
		}

		Guard.push(Text.to_string());
	}

	/// Number of retained diagnostic lines.
	pub fn Count(&self) -> usize {
		match self.Records.lock() {
			Ok(Guard) => Guard.len(),

			Err(Poisoned) => Poisoned.into_inner().len(),
		}
	}
}

/// The one generic surface primitive for every pattern `P`.
pub struct Surface<P: SurfacePattern> {
	/// Compatibility mirror of the descriptor row; operations read the
	/// canonical `Notice<SurfaceKind>` body.
	pub Descriptor: super::Descriptor::Struct,

	/// Canonical `Notice<SurfaceKind>` wrapper carrying the descriptor body.
	pub Notice: crate::Notice::SurfaceDescriptor,

	/// Cancellation/disposal scope owned by this surface.
	pub Scope: Hosted::Time::Scope::Scope,

	/// Bounded diagnostics owned by this surface.
	pub Diagnostics: Diagnostics,

	/// Codec identity from the descriptor row.
	pub Codec: String,

	/// Router identity from the descriptor row.
	pub Router: String,

	/// Owner gate identity from the descriptor row.
	pub OwnerGate: String,

	/// Effect ledger identity from the descriptor row.
	pub EffectLedger: String,

	Marker: PhantomData<fn() -> P>,
}

impl<P: SurfacePattern> Surface<P> {
	/// Builds a surface over one validated descriptor row.
	pub fn New(Descriptor: super::Descriptor::Struct) -> Self {
		let Notice = crate::Notice::SurfaceDescriptor::From_Body(
			Descriptor.ID.clone(),
			Descriptor.clone(),
		);

		Self {
			Codec: Notice.Body.Codec.clone(),

			Router: format!(
				"{}/{}",
				Notice.Body.Kind.As_Str(),
				Notice.Body.Shape
			),

			OwnerGate: Notice.Body.Owner.clone(),

			EffectLedger: Notice.Body.EffectPolicy.clone(),

			Descriptor: Notice.Body.clone(),

			Notice,

			Scope: Hosted::Time::Scope::Scope::New(),

			Diagnostics: Diagnostics::default(),

			Marker: PhantomData,
		}
	}

	/// Describe: the descriptor row of this surface through its Notice body.
	pub fn Describe(&self) -> &super::Descriptor::Struct { &self.Notice.Body }

	/// Validate: the descriptor row through the shared validator and Notice
	/// hook.
	pub fn Validate(&self) -> Result<(), String> {
		super::Validate::Descriptor(&self.Notice.Body)?;

		self.Notice.Validate()
	}

	/// Route: the route identity of this surface.
	pub fn Route(&self) -> Option<String> {
		DescriptorRouter.Route(&self.Notice.Body)
	}

	/// Verify: the verified-contract consistency of this surface.
	pub fn Verify(&self) -> Result<(), String> {
		self.Validate()?;

		if self.Notice.Body.Verification
			== super::State::Verification::Enum::None
		{
			return Err(format!(
				"surface `{}`: no verification evidence",
				self.Notice.Body.ID
			));
		}

		Ok(())
	}

	/// Project: the descriptor row as data for the typed projection.
	pub fn Project(&self) -> super::Descriptor::Struct { self.Notice.Project() }

	/// Execute: admit the owner, record the effect and diagnostics, run the
	/// handler under this surface's scope.
	pub fn Execute<F>(
		&self,

		Request: P::Request,

		Handler: F,
	) -> Result<P::Response, String>
	where
		F: FnOnce(&Self, P::Request) -> Result<P::Response, String>, {
		self.Validate()?;

		let Gate = FixedOwnerGate { Owner: self.Notice.Body.Owner.clone() };

		Gate.Admit(&self.Notice.Body.Owner)?;

		if self.Scope.Is_Cancelled() {
			return Err(format!(
				"surface `{}`: scope is cancelled",
				self.Notice.Body.ID
			));
		}

		let Ledger = MemoryEffectLedger::New(1024);

		if self.Notice.Body.EffectPolicy != "None" {
			Ledger.Record(&self.Notice.Body.ID)?;
		}

		self.Diagnostics.Record(&format!("execute {}", self.Notice.Body.ID));

		Handler(self, Request)
	}

	/// Closes the surface scope and runs its cleanups.
	pub fn Close(&self) { self.Scope.Dispose(); }
}

/// The communication specialization of `Surface<P>` carrying its transport.
pub struct Bridge<P: CommunicationPattern> {
	/// The shared generic surface primitive.
	pub Inner: Surface<P>,

	/// Transport carrier for this bridge.
	pub Transport: P::Transport,
}

impl<P: CommunicationPattern> Bridge<P> {
	/// Builds one bridge through the generic factory; there is no per-pattern
	/// struct.
	pub fn New(
		Descriptor: super::Descriptor::Struct,

		Transport: P::Transport,
	) -> Self {
		Self { Inner: Surface::New(Descriptor), Transport }
	}

	/// The shared surface primitive.
	pub fn Surface(&self) -> &Surface<P> { &self.Inner }

	/// The canonical Notice body carried by the shared surface primitive.
	pub fn Notice(&self) -> &crate::Notice::SurfaceDescriptor {
		&self.Inner.Notice
	}

	/// Describe through the shared surface primitive's Notice body.
	pub fn Describe(&self) -> &super::Descriptor::Struct {
		self.Inner.Describe()
	}

	/// Validate through the shared surface primitive.
	pub fn Validate(&self) -> Result<(), String> { self.Inner.Validate() }

	/// Verify through the shared surface primitive.
	pub fn Verify(&self) -> Result<(), String> { self.Inner.Verify() }

	/// Project through the shared surface primitive's Notice body.
	pub fn Project(&self) -> super::Descriptor::Struct { self.Inner.Project() }

	/// One request through the surface primitive.
	pub fn Request<F>(
		&self,

		Request: P::Request,

		Handler: F,
	) -> Result<P::Response, String>
	where
		F: FnOnce(&Surface<P>, P::Request) -> Result<P::Response, String>, {
		self.Inner.Execute(Request, Handler)
	}

	/// Closes the bridge scope.
	pub fn Close(&self) { self.Inner.Close(); }
}

use std::{marker::PhantomData, sync::Mutex};

use super::Pattern::{CommunicationPattern, SurfacePattern};
