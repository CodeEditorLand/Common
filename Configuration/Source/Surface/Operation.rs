//! # Surface::Operation: generic Describe/Validate/Route/Execute/Verify/Project over Surface<P>
//!
//! ## Contract
//!
//! - The six operations are generic over `P: SurfacePattern` and delegate to the
//!   one `Surface<P>` primitive; there is no per-pattern or per-gap operation.
//! - `Describe` returns the descriptor row; `Validate` runs closure conformance;
//!   `Route` resolves the route identity and refuses a disabled row; `Execute`
//!   refuses disabled or unimplemented rows before delegating to
//!   `Surface<P>::Execute`; `Verify` refuses any open gap before delegating to
//!   `Surface<P>::Verify`; `Project` returns the descriptor row as projection data.
//! - Every operation validates first, so a hand-defined source, missing anchor or
//!   invalid state is refused with a typed `Err(String)`.
//!
//! ## Limits
//!
//! - Thin generic wrappers over `Surface<P>`; the transport, codec, scope, owner
//!   gate, effect ledger and diagnostics stay owned by `Surface::Runtime` and the
//!   owning Elements.

/// Describe: the descriptor row of one surface.
pub fn Describe<P: SurfacePattern>(Surface: &Runtime::Surface<P>) -> &Descriptor::Struct {

	Surface.Describe()
}

/// Validate: closure conformance of one surface row.
pub fn Validate<P: SurfacePattern>(Surface: &Runtime::Surface<P>) -> Result<(), String> {

	Conform::Descriptor(Surface.Describe())
}

/// Route: the route identity of one surface, refusing disabled or invalid rows.
pub fn Route<P: SurfacePattern>(Surface: &Runtime::Surface<P>) -> Result<String, String> {

	Validate::<P>(Surface)?;

	let Row = Surface.Describe();

	if Plan::Is_Disabled(Row) {
		return Err(format!(
			"surface `{}`: disabled by policy and cannot be routed",

			Row.ID
		));
	}

	Surface
		.Route()
		.ok_or_else(|| format!("surface `{}`: no route identity", Row.ID))
}

/// Execute: closure-aware execution; refuses disabled or unimplemented rows and
/// delegates to the shared `Surface<P>::Execute` primitive.
pub fn Execute<P: SurfacePattern, F>(
	Surface: &Runtime::Surface<P>,

	Request: P::Request,

	Handler: F,
) -> Result<P::Response, String>
where
	F: FnOnce(&Runtime::Surface<P>, P::Request) -> Result<P::Response, String>,

{

	Validate::<P>(Surface)?;

	let Row = Surface.Describe();

	if Plan::Is_Disabled(Row) {
		return Err(format!(
			"surface `{}`: disabled by policy and cannot execute",

			Row.ID
		));
	}

	if Row.State < Lifecycle::Enum::Implemented || Row.Implementation.Is_Missing_Or_Stub() {
		return Err(format!(
			"surface `{}`: not implemented (state `{}`, implementation `{}`)",

			Row.ID,

			Row.State.As_Str(),

			Row.Implementation.As_Str()
		));
	}

	Surface.Execute(Request, Handler)
}

/// Verify: closure-aware verification; refuses a row that still has an open gap
/// and delegates to the shared `Surface<P>::Verify` primitive.
pub fn Verify<P: SurfacePattern>(Surface: &Runtime::Surface<P>) -> Result<(), String> {

	Validate::<P>(Surface)?;

	let Row = Surface.Describe();

	if let Some(Gap) = Plan::Of(Row) {
		let Steps: Vec<&str> = Gap.Steps.iter().map(|Each| Each.As_Str()).collect();

		return Err(format!(
			"surface `{}`: open gap `{}` requires steps [{}]",

			Row.ID,

			Gap.Kind.As_Str(),

			Steps.join(", ")
		));
	}

	Surface.Verify()
}

/// Project: the descriptor row of one surface as typed projection data.
pub fn Project<P: SurfacePattern>(Surface: &Runtime::Surface<P>) -> Descriptor::Struct {

	Surface.Project()
}

use crate::Surface::Pattern::SurfacePattern;

use crate::Surface::{Descriptor, Implementation, Lifecycle, Runtime};

use crate::Surface::Gap as Plan;

use crate::Surface::Validate::Conform;

