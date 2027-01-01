//! # Surface::Gap::Graph: gap closure over canonical Notice rows and Link relations
//!
//! ## Contract
//!
//! - There is no second graph owner: surface rows are canonical
//!   `crate::Notice::SurfaceDescriptor` rows (`Notice<SurfaceKind>`), gap rows
//!   are canonical `crate::Notice::Gap` rows (`Notice<GapKind>`), and every
//!   relation edge is a canonical `crate::Notice::Link<R>` container with core
//!   relation markers (`Owns`, `Encodes`, `Routes`, `Guards`, `Verifies`,
//!   `Implements`, `Projects`, `Derives`, `Profiles`, `Versions`, `Measures`).
//! - `Build(Rows)` validates the rows through
//!   `Surface::Validate::Conform::Rows` and builds the typed graph; `Validate`
//!   checks node/edge integrity; `Verify` runs the descriptor conformance gate
//!   on every surface node and refuses a gap without closure steps; `Evaluate`
//!   verifies and measures; `Compose` concatenates two typed graphs; `Describe`
//!   returns the graph summary.
//! - `Counts` is the typed domain measurement (`Surface`, `Gaps`, `Edges`).
//!
//! ## Limits
//!
//! - In-memory typed rows and links only; redb rows and generated projections
//!   remain with `Store::Derived` and the Maintain Codegen owners.

/// One typed closure graph: surface rows, gap rows and typed relation links.
#[derive(Debug, Clone, Default)]
pub struct GapGraphRow {
	/// Surface descriptor rows (canonical `Notice<SurfaceKind>`).
	pub Surface: Vec<crate::Notice::SurfaceDescriptor>,

	/// Open gap rows (canonical `Notice<GapKind>`).
	pub Gaps: Vec<crate::Notice::Gap>,

	/// Gap -> surface `Implements` links.
	pub Gap_Edges: Vec<crate::Notice::Link<crate::Notice::Implements>>,

	/// Surface -> owner `Owns` links.
	pub Owns: Vec<crate::Notice::Link<crate::Notice::Owns>>,

	/// Surface -> codec `Encodes` links.
	pub Encodes: Vec<crate::Notice::Link<crate::Notice::Encodes>>,

	/// Surface -> route `Routes` links.
	pub Routes: Vec<crate::Notice::Link<crate::Notice::Routes>>,

	/// Surface -> guard `Guards` links.
	pub Guards: Vec<crate::Notice::Link<crate::Notice::Guards>>,

	/// Surface -> test/certificate `Verifies` links.
	pub Verifies: Vec<crate::Notice::Link<crate::Notice::Verifies>>,

	/// Surface -> implementation `Implements` links.
	pub Implements: Vec<crate::Notice::Link<crate::Notice::Implements>>,

	/// Surface -> projection `Projects` links.
	pub Projects: Vec<crate::Notice::Link<crate::Notice::Projects>>,

	/// Surface -> source `Derives` links.
	pub Derives: Vec<crate::Notice::Link<crate::Notice::Derives>>,

	/// Surface -> tier/capability `Profiles` links.
	pub Profiles: Vec<crate::Notice::Link<crate::Notice::Profiles>>,

	/// Surface -> provenance `Versions` links.
	pub Versions: Vec<crate::Notice::Link<crate::Notice::Versions>>,

	/// Surface -> family/weight `Measures` links.
	pub Measures: Vec<crate::Notice::Link<crate::Notice::Measures>>,
}

/// Typed domain counts of one closure graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
	/// Number of surface rows (ContainerCount, 1 Container = 1 C).
	pub Surface: crate::Notice::ContainerCount,

	/// Number of open gap rows.
	pub Gaps: crate::Notice::ContainerCount,

	/// Number of relation links.
	pub Edges: crate::Notice::ContainerCount,
}

impl Counts {
	/// Total measured containers.
	pub fn Total(&self) -> crate::Notice::ContainerCount {
		self.Surface.Saturating_Add(self.Gaps).Saturating_Add(self.Edges)
	}
}

fn Link_Of<R: crate::Notice::Relation>(
	From: &str,

	To: &str,

	Label: &str,
) -> crate::Notice::Link<R> {
	crate::Notice::Link::<R>::New(
		From.to_string(),
		To.to_string(),
		Label.to_string(),
	)
}

/// Builds the typed closure graph from descriptor rows.
///
/// # Errors
///
/// Returns the conformance refusal when any row is invalid, hand-defined,
/// duplicated or lacks concrete anchors.
pub fn Build(
	Rows: &[super::super::Descriptor::Struct],
) -> Result<GapGraphRow, String> {
	super::super::Validate::Conform::Rows(Rows)?;

	let Surface: Vec<crate::Notice::SurfaceDescriptor> = Rows
		.iter()
		.map(|Row| {
			crate::Notice::SurfaceDescriptor::From_Body(
				Row.ID.clone(),
				Row.clone(),
			)
		})
		.collect();

	let mut Out = GapGraphRow { Surface, ..GapGraphRow::default() };

	for Row in Rows {
		let From = Row.ID.clone();

		Out.Owns.push(Link_Of::<crate::Notice::Owns>(
			&From,
			&format!("Owner/{}", Row.Owner),
			&Row.Owner,
		));

		Out.Encodes.push(Link_Of::<crate::Notice::Encodes>(
			&From,
			&format!("Codec/{}", Row.Codec),
			&Row.Codec,
		));

		Out.Routes.push(Link_Of::<crate::Notice::Routes>(
			&From,
			&format!("Route/{}/{}", Row.Kind.As_Str(), Row.Shape),
			&format!("{}/{}", Row.Kind.As_Str(), Row.Shape),
		));

		Out.Guards.push(Link_Of::<crate::Notice::Guards>(
			&From,
			&format!("Guard/{}", Row.Guard),
			&Row.Guard,
		));

		Out.Verifies.push(Link_Of::<crate::Notice::Verifies>(
			&From,
			&format!("Test/{}", Row.Tests),
			&Row.Tests,
		));

		Out.Verifies.push(Link_Of::<crate::Notice::Verifies>(
			&From,
			&format!("Certificate/{}", Row.Certificate),
			&Row.Certificate,
		));

		Out.Implements.push(Link_Of::<crate::Notice::Implements>(
			&From,
			&format!("Implementation/{}", Row.Implementation.As_Str()),
			Row.Implementation.As_Str(),
		));

		Out.Projects.push(Link_Of::<crate::Notice::Projects>(
			&From,
			&format!("Projection/{}", Row.Family),
			&Row.Family,
		));

		Out.Derives.push(Link_Of::<crate::Notice::Derives>(
			&From,
			&format!("Source/{}", Row.Source),
			&Row.Source,
		));

		if !Row.Tier.trim().is_empty() {
			Out.Profiles.push(Link_Of::<crate::Notice::Profiles>(
				&From,
				&format!("Tier/{}", Row.Tier),
				&Row.Tier,
			));
		}

		if !Row.Capability.trim().is_empty() {
			Out.Profiles.push(Link_Of::<crate::Notice::Profiles>(
				&From,
				&format!("Capability/{}", Row.Capability),
				&Row.Capability,
			));
		}

		Out.Versions.push(Link_Of::<crate::Notice::Versions>(
			&From,
			&format!("Version/{}", Row.Provenance),
			&Row.Provenance,
		));

		Out.Measures.push(Link_Of::<crate::Notice::Measures>(
			&From,
			&format!("Family/{}", Row.Family),
			&Row.Family,
		));

		Out.Measures.push(Link_Of::<crate::Notice::Measures>(
			&From,
			&format!("Weight/{}", Row.Weight),
			&Row.Weight.to_string(),
		));

		if let Some(Gap) = super::Of(Row) {
			Out.Gaps.push(crate::Notice::Gap::From_Body(
				Gap.ID.clone(),
				Gap.clone(),
			));

			Out.Gap_Edges.push(Link_Of::<crate::Notice::Implements>(
				&Gap.ID,
				&format!("Surface/{}", Gap.ID),
				"Implement",
			));
		}
	}

	Ok(Out)
}

/// Validates node uniqueness, gap steps and every link endpoint.
pub fn Validate(Closure: &GapGraphRow) -> Result<(), String> {
	let mut Surface_IDs: std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Node in &Closure.Surface {
		if Node.NoticeID.trim().is_empty() {
			return Err(String::from(
				"notice-gap-graph: surface node id must not be empty",
			));
		}

		if !Surface_IDs.insert(Node.NoticeID.clone()) {
			return Err(format!(
				"notice-gap-graph: duplicate surface node `{}`",
				Node.NoticeID
			));
		}
	}

	let mut Gap_IDs: std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Node in &Closure.Gaps {
		if Node.NoticeID.trim().is_empty() {
			return Err(String::from(
				"notice-gap-graph: gap node id must not be empty",
			));
		}

		if !Gap_IDs.insert(Node.NoticeID.clone()) {
			return Err(format!(
				"notice-gap-graph: duplicate gap node `{}`",
				Node.NoticeID
			));
		}

		if Node.Body.Steps.is_empty() {
			return Err(format!(
				"notice-gap-graph: gap `{}` has no closure steps",
				Node.NoticeID
			));
		}
	}

	let mut Edges: Vec<(&str, &str, &str)> = Vec::new();

	for (From, To, Label) in Collect(&Closure.Owns) {
		Edges.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Encodes) {
		Edges.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Routes) {
		Edges.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Guards) {
		Edges.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Verifies) {
		Edges.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Implements) {
		Edges.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Projects) {
		Edges.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Derives) {
		Edges.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Profiles) {
		Edges.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Versions) {
		Edges.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Measures) {
		Edges.push((From, To, Label));
	}

	Check_Edges(&Edges, &Surface_IDs)?;

	for &(Source, Target, Label) in &Collect(&Closure.Gap_Edges) {
		if !Gap_IDs.contains(Source) {
			return Err(format!(
				"notice-gap-graph: gap edge `{Source}` -> `{Target}` has no gap node"
			));
		}

		if Target != format!("Surface/{Source}").as_str()
			|| Label.trim().is_empty()
		{
			return Err(format!(
				"notice-gap-graph: gap edge `{Source}` -> `{Target}` must target its surface"
			));
		}
	}

	Ok(())
}

/// Validates the graph and runs the descriptor conformance gate on every
/// surface node.
pub fn Verify(Closure: &GapGraphRow) -> Result<(), String> {
	Validate(Closure)?;

	for Node in &Closure.Surface {
		super::super::Validate::Conform::Descriptor(&Node.Body)?;
	}

	Ok(())
}

/// Measures the typed graph into domain counts.
pub fn Measure(Closure: &GapGraphRow) -> Counts {
	Counts {
		Surface: crate::Notice::ContainerCount(Closure.Surface.len() as u64),

		Gaps: crate::Notice::ContainerCount(Closure.Gaps.len() as u64),

		Edges: crate::Notice::ContainerCount(
			(Closure.Owns.len()
				+ Closure.Encodes.len()
				+ Closure.Routes.len()
				+ Closure.Guards.len()
				+ Closure.Verifies.len()
				+ Closure.Implements.len()
				+ Closure.Projects.len()
				+ Closure.Derives.len()
				+ Closure.Profiles.len()
				+ Closure.Versions.len()
				+ Closure.Measures.len()
				+ Closure.Gap_Edges.len()) as u64,
		),
	}
}

/// Generic evaluator: verify the graph through the gate and measure it.
pub fn Evaluate(Closure: &GapGraphRow) -> Result<Counts, String> {
	Verify(Closure)?;

	Ok(Measure(Closure))
}

/// Composes two typed closure graphs by concatenating their typed rows and
/// links.
pub fn Compose(Left: &GapGraphRow, Right: &GapGraphRow) -> GapGraphRow {
	let mut Out = Left.clone();

	Out.Surface.extend(Right.Surface.iter().cloned());

	Out.Gaps.extend(Right.Gaps.iter().cloned());

	Out.Gap_Edges.extend(Right.Gap_Edges.iter().cloned());

	Out.Owns.extend(Right.Owns.iter().cloned());

	Out.Encodes.extend(Right.Encodes.iter().cloned());

	Out.Routes.extend(Right.Routes.iter().cloned());

	Out.Guards.extend(Right.Guards.iter().cloned());

	Out.Verifies.extend(Right.Verifies.iter().cloned());

	Out.Implements.extend(Right.Implements.iter().cloned());

	Out.Projects.extend(Right.Projects.iter().cloned());

	Out.Derives.extend(Right.Derives.iter().cloned());

	Out.Profiles.extend(Right.Profiles.iter().cloned());

	Out.Versions.extend(Right.Versions.iter().cloned());

	Out.Measures.extend(Right.Measures.iter().cloned());

	Out
}

/// Describes the typed graph with surface, gap and edge counts.
pub fn Describe(Closure: &GapGraphRow) -> String {
	let Counts = Measure(Closure);

	format!(
		"surface-gap-graph surface={} gaps={} edges={}",
		Counts.Surface.Value(),
		Counts.Gaps.Value(),
		Counts.Edges.Value()
	)
}

/// Flattens every typed `Link<R>` vector into `(From, To, Label)` triples in
/// stable relation order. This is the single relation derivation source for
/// SurfaceGraph::Edges and validation.
pub fn Edges(Closure: &GapGraphRow) -> Vec<(&str, &str, &str)> {
	let mut Out: Vec<(&str, &str, &str)> = Vec::new();

	for (From, To, Label) in Collect(&Closure.Gap_Edges) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Owns) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Encodes) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Routes) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Guards) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Verifies) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Implements) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Projects) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Derives) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Profiles) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Versions) {
		Out.push((From, To, Label));
	}

	for (From, To, Label) in Collect(&Closure.Measures) {
		Out.push((From, To, Label));
	}

	Out
}

fn Collect<R: crate::Notice::Relation>(
	Edges: &[crate::Notice::Link<R>],
) -> Vec<(&str, &str, &str)> {
	Edges
		.iter()
		.map(|Each| {
			(
				Each.Body.From.as_str(),
				Each.Body.To.as_str(),
				Each.Body.Label.as_str(),
			)
		})
		.collect()
}

fn Check_Edges(
	Edges: &[(&str, &str, &str)],

	Sources: &std::collections::BTreeSet<String>,
) -> Result<(), String> {
	for &(Source, Target, Label) in Edges {
		if !Sources.contains(Source) {
			return Err(format!(
				"notice-gap-graph: edge `{Source}` -> `{Target}` has no source node"
			));
		}

		if Target.trim().is_empty() || Label.trim().is_empty() {
			return Err(format!(
				"notice-gap-graph: edge `{Source}` -> `{Target}` has an empty target or label"
			));
		}
	}

	Ok(())
}
