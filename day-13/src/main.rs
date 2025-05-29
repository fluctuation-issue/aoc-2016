use std::collections::{BinaryHeap,HashSet,HashMap};

use day_13::{MazeWallFinder,Walk,Position};

fn find_shortest_path(wall_finder: &MazeWallFinder, start_position: Position, target: Position) -> u32 {
	let mut lowest_cost = u32::MAX;
	let mut visited = HashSet::new();
	let mut heap = BinaryHeap::new();
	heap.push(Walk { cost: 0, position: start_position, target: target.clone() });

	while let Some(walk) = heap.pop() {
		if visited.contains(&walk.position) {
			continue
		}
		visited.insert(walk.position.clone());
		if walk.cost >= lowest_cost {
			continue
		}
		if walk.position == walk.target {
			lowest_cost = walk.cost;
			continue
		}

		for position in generate_new_positions(wall_finder, &walk)
			.into_iter()
			.filter(|position| !visited.contains(position)) {
			let new_walk = Walk { cost: walk.cost + 1, position, target: target.clone() };
			heap.push(new_walk);
		}
	}

	lowest_cost
}

fn find_shortest_path_with_intermediate_positions(wall_finder: &MazeWallFinder, start_position: Position, target: Position) -> (u32, Vec<Walk>) {
	let mut lowest_cost = u32::MAX;
	let mut visited = HashSet::new();
	let mut heap = BinaryHeap::new();
	heap.push(Walk { cost: 0, position: start_position, target: target.clone() });

	let mut intermediate = Vec::new();

	while let Some(walk) = heap.pop() {
		if visited.contains(&walk.position) {
			continue
		}
		visited.insert(walk.position.clone());
		if walk.cost >= lowest_cost {
			continue
		}
		if walk.position == walk.target {
			lowest_cost = walk.cost;
			continue
		}

		for position in generate_new_positions(wall_finder, &walk)
			.into_iter()
			.filter(|position| !visited.contains(position)) {
			let new_walk = Walk { cost: walk.cost + 1, position, target: target.clone() };
			heap.push(new_walk);
		}
		intermediate.push(walk);
	}

	(lowest_cost, intermediate)
}

fn generate_new_positions(maze_wall_finder: &MazeWallFinder, walk: &Walk) -> Vec<Position> {
	let mut positions = Vec::new();
	if walk.position.x() > 0 {
		positions.push(generate_new_position_if_target_is_not_wall(maze_wall_finder, Position::new(walk.position.x() - 1, walk.position.y())));
	}
	if walk.position.y() > 0 {
		positions.push(generate_new_position_if_target_is_not_wall(maze_wall_finder, Position::new(walk.position.x(), walk.position.y() - 1)));
	}
	positions.push(generate_new_position_if_target_is_not_wall(maze_wall_finder, Position::new(walk.position.x() + 1, walk.position.y())));
	positions.push(generate_new_position_if_target_is_not_wall(maze_wall_finder, Position::new(walk.position.x(), walk.position.y() + 1)));
	positions.into_iter().flatten().collect()
}

fn generate_new_position_if_target_is_not_wall(maze_wall_finder: &MazeWallFinder, target: Position) -> Option<Position> {
	if maze_wall_finder.is_wall_at(target.x(), target.y()) {
		None
	} else {
		Some(target)
	}
}

fn part_1(office_designer_favorite_number: u32, target_x: u32, target_y: u32) -> u32 {
	let start_position = Position::new(1, 1);
	let maze_wall_finder = MazeWallFinder::new(office_designer_favorite_number);
	let target = Position::new(target_x, target_y);
	find_shortest_path(&maze_wall_finder, start_position, target)
}

fn find_reachable_positions(office_designer_favorite_number: u32, start_position: Position, target_distance: u32) -> HashSet<Position> {
	let min_x = std::cmp::max(start_position.x() as i32 - target_distance as i32, 0) as u32;
	let min_y = std::cmp::max(start_position.y() as i32 - target_distance as i32, 0) as u32;
	let top_left_search = Position::new(min_x, min_y);
	let bottom_right_search = Position::new(start_position.x() + target_distance, start_position.y() + target_distance);

	let maze_wall_finder = MazeWallFinder::new(office_designer_favorite_number);
	let mut reached = HashMap::new();

	for y in top_left_search.y()..=bottom_right_search.y()-top_left_search.y() {
		for x in top_left_search.x()..=bottom_right_search.x()-top_left_search.x() {
			let target = Position::new(x, y);
			if should_skip(&maze_wall_finder, &start_position, &target, &reached, target_distance) {
				reached.insert(target, u32::MAX);
				continue
			}

			let (minimum_steps, intermediate) = find_shortest_path_with_intermediate_positions(&maze_wall_finder, start_position.clone(), target.clone());
			reached.insert(target, minimum_steps);
			for walk in intermediate {
				reached.insert(walk.position, walk.cost);
			}
		}
	}
	reached.into_iter().filter_map(|(key, value)| if value <= target_distance { Some(key) } else { None }).collect()
}

fn should_skip(wall_finder: &MazeWallFinder, start_position: &Position, target: &Position, reached: &HashMap<Position, u32>, target_distance: u32) -> bool {
	if wall_finder.is_wall_at(target.x(), target.y()) {
		true
	} else {
		let is_start_position = target == start_position;
		let was_already_searched = reached.contains_key(target);
		let too_far_away = start_position.taxicab_distance_to(target) > target_distance;
		is_start_position || was_already_searched || too_far_away
	}
}

fn part_2(office_designer_favorite_number: u32) -> u32 {
	let start_position = Position::new(1, 1);
	let reachable_positions = find_reachable_positions(office_designer_favorite_number, start_position, 50);
	reachable_positions.len() as u32
}

fn main() -> aoc_utils::Result {
	let office_designer_favorite_number = aoc_utils::input::read_lines()?
		.next()
		.expect("could not read first line")?
		.parse::<u32>()?;
	let minimum_steps = part_1(office_designer_favorite_number, 31, 39);
	println!("Minimum number of steps is: {}", aoc_utils::output::highlight(minimum_steps));

	let reached_positions = part_2(office_designer_favorite_number);
	println!("Reachable positions: {}", aoc_utils::output::highlight(reached_positions));
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::part_1;

	#[test]
	fn test_example_part_1() {
		aoc_utils::test::assert_solution_from_example(
			|mut lines| {
				let office_designer_favorite_number = lines
					.next()
					.expect("could not read first line")?
					.parse::<u32>()?;
				Ok(part_1(office_designer_favorite_number, 7, 4))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			11,
		)
		.expect("could not parse example");
	}
}
