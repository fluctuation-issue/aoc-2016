use day_24::Permutator;

use std::collections::{HashSet,BinaryHeap,HashMap};

#[derive(Clone,Debug)]
enum Block {
	Wall,
	Case,
	Target(u32),
}

#[derive(Eq,PartialEq,Hash,Clone,Debug)]
struct Position {
	x: usize,
	y: usize,
}

impl Position {
	fn origin() -> Self {
		Self { x: 0, y: 0 }
	}
}

#[derive(Eq,PartialEq,Hash,Clone)]
struct State {
	cost: usize,
	position: Position,
	visited: Vec<u32>,
}

impl std::cmp::Ord for State {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.cost.cmp(&self.cost)
			.then_with(|| self.visited.len().cmp(&other.visited.len()))
	}
}

impl std::cmp::PartialOrd for State {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

fn parse_blocks(input: &str) -> (usize, usize, Position, Vec<Block>) {
	let mut width = 0;
	let mut height = 0;
	let mut blocks = Vec::new();
	let mut origin = Position::origin();
	for line in input.split('\n') {
		if line.is_empty() {
			break
		}
		if width > 0 {
			assert_eq!(line.len(), width);
		} else {
			width = line.len();
		}
		height += 1;
		for (x, character) in line.chars().enumerate() {
			match character {
				'#' => blocks.push(Block::Wall),
				'.' => blocks.push(Block::Case),
				'0' => {
					origin.x = x;
					origin.y = height - 1;
					blocks.push(Block::Case);
				},
				character if ('1'..='9').contains(&character) => blocks.push(Block::Target(character.to_digit(10).unwrap())),
				_ => panic!("unexpected map character"),
			}
		}
	}

	(width, height, origin, blocks)
}

fn new_positions(width: usize, height: usize, state: &State) -> Vec<Position> {
	let mut positions = Vec::new();
	if state.position.x > 0 {
		positions.push(Position { x: state.position.x - 1, y: state.position.y });
	}
	if state.position.x + 1 < width {
		positions.push(Position { x: state.position.x + 1, y: state.position.y });
	}
	if state.position.y > 0 {
		positions.push(Position { x: state.position.x, y: state.position.y - 1 });
	}
	if state.position.y + 1 < height {
		positions.push(Position { x: state.position.x, y: state.position.y + 1 });
	}
	positions
}

fn find_minimum_steps(blocks: &[Block], width: usize, height: usize, origin: Position) -> usize {
	let targets_count = blocks.iter().filter(|block| matches!(block, Block::Target(_)) ).count();
	let mut heap = BinaryHeap::new();
	let initial_state = State { cost: 0, position: origin, visited: vec![]};
	heap.push(initial_state);
	let mut min_cost = usize::MAX;

	let mut done_states = HashSet::new();

	while let Some(state) = heap.pop() {
		if state.cost >= min_cost {
			continue
		}
		if state.visited.len() == targets_count {
			min_cost = std::cmp::min(min_cost, state.cost);
			continue
		}
		if done_states.contains(&state) {
			continue
		}
		eprint!("\x1b[1A\x1b[K");
		eprintln!("min cost: {} / states: {} / done: {} / current cost: {} / visited: {}/{} {:?}", min_cost, heap.len(), done_states.len(), state.cost, state.visited.len(), targets_count, state.visited);

		for new_position in new_positions(width, height, &state) {
			let new_visited = match blocks[new_position.x + new_position.y * width] {
				Block::Wall => continue,
				Block::Case => state.visited.clone(),
				Block::Target(target) => {
					let mut visited = state.visited.clone();
					if !visited.contains(&target) {
						visited.push(target);
						visited.sort_unstable();
					}
					visited
				}
			};
			let new_state = State { cost: state.cost + 1, position: new_position, visited: new_visited };
			heap.push(new_state);
		}

		done_states.insert(state.clone());
	}
	min_cost
}

fn find_minimum_steps_to(blocks: &[Block], width: usize, height: usize, origin: Position, target: Position) -> usize {
	let mut heap = BinaryHeap::new();
	let initial_state = State { cost: 0, position: origin, visited: vec![]};
	heap.push(initial_state);
	let mut min_cost = usize::MAX;
	let mut done_states = HashSet::new();

	while let Some(state) = heap.pop() {
		if state.cost >= min_cost {
			continue
		}
		if state.position == target {
			min_cost = std::cmp::min(min_cost, state.cost);
			continue
		}
		if done_states.contains(&state) {
			continue
		}

		for new_position in new_positions(width, height, &state) {
			let new_visited = match blocks[new_position.x + new_position.y * width] {
				Block::Wall => continue,
				Block::Case => state.visited.clone(),
				Block::Target(target) => {
					let mut visited = state.visited.clone();
					if !visited.contains(&target) {
						visited.push(target);
						visited.sort_unstable();
					}
					visited
				}
			};
			let new_state = State { cost: state.cost + 1, position: new_position, visited: new_visited };
			heap.push(new_state);
		}

		done_states.insert(state);
	}
	min_cost
}

fn find_minimum_steps_returning_to_zero(blocks: &[Block], width: usize, height: usize, origin: Position) -> usize {
	let mut number_positions = vec![origin];
	for y in 0..height {
		for x in 0..width {
			if let Block::Target(_) = blocks[x + y * width] {
				number_positions.push(Position { x, y });
			}
		}
	}

	let mut distances = HashMap::new();
	for i in 0..number_positions.len()-1 {
		for j in i+1..number_positions.len() {
			let point_a = number_positions[i].clone();
			let point_b = number_positions[j].clone();
			distances.insert((i, j), find_minimum_steps_to(blocks, width, height, point_a, point_b));
			eprintln!("{:?}", distances);
		}
	}

	eprintln!("{:?}", distances);

	let mut min_distance = usize::MAX;
	let number_indexes = (1..number_positions.len()).collect::<Vec<_>>();
	for indexes in Permutator::new(&number_indexes) {
		let mut current_distance = *distances.get(&(0, *indexes[0])).unwrap();
		for i in 0..indexes.len()-1 {
			let a = *indexes[i];
			let b = *indexes[i+1];
			let coordinates = (std::cmp::min(a, b), std::cmp::max(a, b));
			current_distance += *distances.get(&coordinates).unwrap();
		}
		current_distance += *distances.get(&(0, *indexes[indexes.len()-1])).unwrap();

		if current_distance < min_distance {
			min_distance = current_distance;
		}
	}
	min_distance
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines_to_vec()?;
	let input = lines.join("\n");
	let (width, height, origin, blocks) = parse_blocks(&input);
	let minimum_steps = find_minimum_steps(&blocks, width, height, origin.clone());
	println!("Minimum steps: {}", aoc_utils::output::highlight(minimum_steps));

	let minimum_steps = find_minimum_steps_returning_to_zero(&blocks, width, height, origin);
	println!("Minimum steps to reach targets and return to zero: {}", aoc_utils::output::highlight(minimum_steps));

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{parse_blocks,find_minimum_steps};

	#[test]
	fn test_find_minimum_steps() {
		let map = r#"###########
#0.1.....2#
#.#######.#
#4.......3#
###########"#;
		let (width, height, origin, blocks) = parse_blocks(map);
		assert_eq!(find_minimum_steps(&blocks, width, height, origin), 14);
	}
}
