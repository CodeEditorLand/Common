//! # Transport::Policy::Render::Writer::SortedWireOrder: indices of Wires sorted by exact wire string

/// Indices of `Wires` sorted by exact wire string for binary-search lookup.
pub fn Fn(Wires: &[String]) -> Vec<usize> {
	let mut Order: Vec<usize> = (0..Wires.len()).collect();

	Order.sort_by(|Left, Right| Wires[*Left].cmp(&Wires[*Right]));

	Order
}
