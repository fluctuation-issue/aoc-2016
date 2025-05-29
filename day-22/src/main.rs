use std::collections::{HashMap, HashSet};

use day_22::{get_viable_pairs_count, is_viable_pair, parse_nodes, GridNode, GridPosition};

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let nodes = parse_nodes(lines)?;
	part_1(&nodes);
	part_2(&nodes);
	Ok(())
}

fn part_1(nodes: &HashMap<GridPosition, GridNode>) {
	let node_values = nodes.values().map(Clone::clone).collect::<Vec<_>>();
	let number_of_viable_pairs = get_viable_pairs_count(&node_values);
	println!(
		"Number of viable pairs: {}",
		aoc_utils::output::highlight(number_of_viable_pairs)
	);
}

fn part_2(nodes: &HashMap<GridPosition, GridNode>) {
	use path_finding::map_2d::shortest_path;
	use path_finding::map_2d::Point;

	fn get_neighbours(
		current: Point<u32>,
		nodes: &HashMap<GridPosition, GridNode>,
		walls: &HashSet<GridPosition>,
	) -> impl std::iter::Iterator<Item = Point<u32>> {
		let mut result = vec![
			Point::new(current.x + 1, current.y),
			Point::new(current.x, current.y + 1),
		];
		if current.x > 0 {
			result.push(Point::new(current.x - 1, current.y));
		}
		if current.y > 0 {
			result.push(Point::new(current.x, current.y - 1));
		}
		result.into_iter().filter(|point| {
			let position = GridPosition::new(point.x, point.y);
			nodes.contains_key(&position) && !walls.contains(&position)
		})
	}

	let _ = print_grid(&mut std::io::stderr(), nodes, &[]);
	let dimensions = GridDimensions::new(nodes);
	let goal_position = GridPosition::new(dimensions.max_x, 0);
	let start_position = nodes
		.iter()
		.find_map(|(&position, node)| {
			if node.used() == 0 {
				Some(position)
			} else {
				None
			}
		})
		.expect("was unable to identify the empty node");
	eprintln!("goal: {:?}", goal_position);
	eprintln!("start: {:?}", start_position);

	let walls = nodes
		.keys()
		.copied()
		.filter(|position| is_wall(position, nodes))
		.collect::<HashSet<_>>();

	let path = shortest_path::dijkstra(
		|&current_point| get_neighbours(current_point, nodes, &walls),
		Point::new(start_position.x(), start_position.y()),
		Point::new(goal_position.x(), goal_position.y()),
	)
	.expect("could not get shortest path");
	eprintln!("shortest path length: {}", path.len());
	let _ = print_grid(&mut std::io::stderr(), nodes, &path);

	let fewest_steps = path.len() - 1 + (dimensions.width() - 2) * 5;
	println!(
		"the fewest number of steps is: {}",
		aoc_utils::output::highlight(fewest_steps)
	);
}

struct GridDimensions {
	max_x: u32,
	max_y: u32,
}

impl GridDimensions {
	fn new(nodes: &HashMap<GridPosition, GridNode>) -> Self {
		let (max_x, max_y) = nodes.keys().fold((0, 0), |acc, current| {
			(
				std::cmp::max(acc.0, current.x()),
				std::cmp::max(acc.1, current.y()),
			)
		});
		Self { max_x, max_y }
	}

	fn width(&self) -> usize {
		self.max_x as usize + 1
	}

	fn height(&self) -> usize {
		self.max_y as usize + 1
	}
}

fn print_grid<W: std::io::Write>(
	mut writer: W,
	nodes: &HashMap<GridPosition, GridNode>,
	path: &[path_finding::map_2d::Point<u32>],
) -> std::io::Result<()> {
	let grid_dimensions = GridDimensions::new(nodes);
	for y in 0..grid_dimensions.height() {
		for x in 0..grid_dimensions.width() {
			let position = GridPosition::new(x as u32, y as u32);
			let point = path_finding::map_2d::Point::new(x as u32, y as u32);
			let current_node = nodes.get(&position).unwrap();
			if current_node.used() == 0 {
				write!(writer, "_")?;
			} else if is_wall(&position, nodes) {
				write!(writer, "#")?;
			} else if x == grid_dimensions.width() - 1 && y == 0 {
				write!(writer, "G")?;
			} else if path.contains(&point) {
				write!(writer, "O")?;
			} else {
				write!(writer, ".")?;
			}
		}
		writeln!(writer)?;
	}
	Ok(())
}

fn is_wall(current_position: &GridPosition, nodes: &HashMap<GridPosition, GridNode>) -> bool {
	let current_node = nodes.get(current_position).unwrap();
	!nodes.iter().any(|(other_position, other_node)| {
		current_position != other_position
			&& (is_viable_pair(current_node, other_node)
				|| is_viable_pair(other_node, current_node))
	})
}
