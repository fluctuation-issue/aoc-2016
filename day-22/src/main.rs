use std::collections::HashMap;

#[derive(Eq,PartialEq,Hash,Clone,Debug)]
struct GridPosition {
	x: u32,
	y: u32,
}

impl GridPosition {
	fn taxicab_distance(&self, other: &Self) -> u32 {
		((self.x as i32 - other.x as i32).abs() + (self.y as i32 - other.y as i32).abs()) as u32
	}
}

#[derive(Debug)]
enum ParseGridNodeError {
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

#[derive(Eq,PartialEq,Hash,Debug,Clone)]
struct GridNode {
	size: u32,
	used: u32,
}

impl GridNode {
	fn available(&self) -> u32 {
		self.size - self.used
	}

	fn is_empty(&self) -> bool {
		self.used == 0
	}
}

fn parse_nodes(lines: aoc_utils::input::Lines) -> aoc_utils::Result<HashMap<GridPosition,GridNode>> {
	let lines = lines.collect::<std::io::Result<Vec<_>>>()?;
	lines.into_iter()
		.filter_map(|line| {
			let line = line.trim();
			line.strip_prefix("/dev/grid/node-").map(String::from)
		})
		.map(|line| {
			let components = line.split_whitespace().collect::<Vec<_>>();
			let mut coordinates = components[0].split('-');
			let x = coordinates.next().ok_or(ParseGridNodeError::MissingX)?.strip_prefix('x').ok_or(ParseGridNodeError::MissingX)?.parse::<u32>().map_err(ParseGridNodeError::ParseInt)?;
			let y = coordinates.next().ok_or(ParseGridNodeError::MissingY)?.strip_prefix('y').ok_or(ParseGridNodeError::MissingY)?.parse::<u32>().map_err(ParseGridNodeError::ParseInt)?;

			let position = GridPosition { x, y };
			let sizes = components[1..].iter()
				.filter_map(|component| component.strip_suffix('T').map(String::from))
				.map(|component| component.parse::<u32>())
				.collect::<Result<Vec<_>, std::num::ParseIntError>>().map_err(ParseGridNodeError::ParseInt)?;
			Ok((position, GridNode { size: sizes[0], used: sizes[1] }))
		})
			.collect::<aoc_utils::Result<HashMap<GridPosition,GridNode>>>()
}

fn is_viable_pair(a: &GridNode, b: &GridNode) -> bool {
	let node_a_is_not_empty = !a.is_empty();
	let data_from_a_would_fit_on_b = a.used <= b.available();
	node_a_is_not_empty && data_from_a_would_fit_on_b
}

fn get_viable_pairs_count(nodes: &[GridNode]) -> usize {
	let mut result = 0;
	for (i, lnode) in nodes.iter().enumerate() {
		for rnode in nodes[i+1..].iter() {
			if is_viable_pair(lnode, rnode) || is_viable_pair(rnode, lnode) {
				result += 1;
			}
		}
	}
	result
}

#[derive(Eq,PartialEq,Hash,Clone)]
struct State {
	cost: usize,
	goal_data_position: GridPosition,
	nodes: Vec<GridNode>,
}

impl State {
	fn distance_to_origin(&self) -> u32 {
		self.goal_data_position.taxicab_distance(&GridPosition { x: 0, y: 0 })
	}
}

impl std::cmp::Ord for State {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.distance_to_origin().cmp(&self.distance_to_origin())
			.then_with(|| other.cost.cmp(&self.cost))
	}
}

impl std::cmp::PartialOrd for State {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

fn is_wall(current_position: &GridPosition, nodes: &HashMap<GridPosition, GridNode>) -> bool {
	let current_node = nodes.get(current_position).unwrap();
	!nodes.iter().any(|(other_position, other_node)| current_position != other_position && (is_viable_pair(current_node, other_node) || is_viable_pair(other_node, current_node)) )
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let nodes = parse_nodes(lines)?;
	let node_values = nodes.values().map(Clone::clone).collect::<Vec<_>>();
	let number_of_viable_pairs = get_viable_pairs_count(&node_values);
	println!("Number of viable pairs: {}", number_of_viable_pairs);

	let (max_x, max_y) = nodes.keys().fold((0, 0), |acc, current| (std::cmp::max(acc.0, current.x), std::cmp::max(acc.1, current.y)));
	let width = (max_x + 1) as usize;
	let height = (max_y + 1) as usize;
	for y in 0..height {
		for x in 0..width {
			let position = GridPosition { x: x as u32, y: y as u32 };
			let current_node = nodes.get(&position).unwrap();
			if current_node.used == 0 {
				print!("_");
			} else if is_wall(&position, &nodes) {
				print!("#");
			} else if x == width - 1 && y == 0 {
				print!("G");
			} else {
				print!(".");
			}
		}
		println!();
	}
	Ok(())
}
