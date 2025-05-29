use std::collections::HashMap;

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
pub struct GridPosition {
	x: u32,
	y: u32,
}

impl GridPosition {
	pub fn new(x: u32, y: u32) -> Self {
		Self { x, y }
	}

	pub fn x(&self) -> u32 {
		self.x
	}

	pub fn y(&self) -> u32 {
		self.y
	}
}

#[derive(Debug)]
pub enum ParseGridNodeError {
	MissingX,
	MissingY,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseGridNodeError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::MissingX => write!(f, "x is missing"),
			Self::MissingY => write!(f, "y is missing"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseGridNodeError {}

#[derive(Eq, PartialEq, Hash, Debug, Clone)]
pub struct GridNode {
	size: u32,
	used: u32,
}

impl GridNode {
	pub fn used(&self) -> u32 {
		self.used
	}

	fn available(&self) -> u32 {
		self.size - self.used
	}

	fn is_empty(&self) -> bool {
		self.used == 0
	}
}

pub fn parse_nodes(
	lines: aoc_utils::input::Lines,
) -> aoc_utils::Result<HashMap<GridPosition, GridNode>> {
	let lines = lines.collect::<std::io::Result<Vec<_>>>()?;
	lines
		.into_iter()
		.filter_map(|line| {
			let line = line.trim();
			line.strip_prefix("/dev/grid/node-").map(String::from)
		})
		.map(|line| {
			let components = line.split_whitespace().collect::<Vec<_>>();
			let mut coordinates = components[0].split('-');
			let x = coordinates
				.next()
				.ok_or(ParseGridNodeError::MissingX)?
				.strip_prefix('x')
				.ok_or(ParseGridNodeError::MissingX)?
				.parse::<u32>()
				.map_err(ParseGridNodeError::ParseInt)?;
			let y = coordinates
				.next()
				.ok_or(ParseGridNodeError::MissingY)?
				.strip_prefix('y')
				.ok_or(ParseGridNodeError::MissingY)?
				.parse::<u32>()
				.map_err(ParseGridNodeError::ParseInt)?;

			let position = GridPosition { x, y };
			let sizes = components[1..]
				.iter()
				.filter_map(|component| component.strip_suffix('T').map(String::from))
				.map(|component| component.parse::<u32>())
				.collect::<Result<Vec<_>, std::num::ParseIntError>>()
				.map_err(ParseGridNodeError::ParseInt)?;
			Ok((
				position,
				GridNode {
					size: sizes[0],
					used: sizes[1],
				},
			))
		})
		.collect::<aoc_utils::Result<HashMap<GridPosition, GridNode>>>()
}

pub fn is_viable_pair(a: &GridNode, b: &GridNode) -> bool {
	let node_a_is_not_empty = !a.is_empty();
	let data_from_a_would_fit_on_b = a.used <= b.available();
	node_a_is_not_empty && data_from_a_would_fit_on_b
}

pub fn get_viable_pairs_count(nodes: &[GridNode]) -> usize {
	let mut result = 0;
	for (i, lnode) in nodes.iter().enumerate() {
		for rnode in nodes[i + 1..].iter() {
			if is_viable_pair(lnode, rnode) || is_viable_pair(rnode, lnode) {
				result += 1;
			}
		}
	}
	result
}
