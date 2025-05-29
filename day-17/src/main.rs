use std::collections::{BinaryHeap, HashMap};

use md5::{md5, md5_digest_to_hex};

const TARGET: Position = Position { x: 3, y: 3 };
const CODES: [char; 4] = ['U', 'D', 'L', 'R'];
const MOVEMENT_OFFSETS: [(char, (i32, i32)); 4] =
	[('U', (0, -1)), ('D', (0, 1)), ('R', (1, 0)), ('L', (-1, 0))];

#[derive(Eq, PartialEq, Hash)]
struct Position {
	x: u32,
	y: u32,
}

impl Position {
	fn origin() -> Self {
		Self { x: 0, y: 0 }
	}

	fn taxicab_distance_to(&self, other: &Self) -> u32 {
		((self.x as i32 - other.x as i32).abs() + (self.y as i32 - other.y as i32).abs()) as u32
	}
}

#[derive(Eq, PartialEq, Hash)]
struct State {
	path: String,
	position: Position,
}

impl State {
	fn cost(&self) -> usize {
		self.path.len()
	}

	fn taxicab_distance_from_target(&self) -> u32 {
		self.position.taxicab_distance_to(&TARGET)
	}
}

impl std::cmp::Ord for State {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.cost().cmp(&self.cost()).then_with(|| {
			self.taxicab_distance_from_target()
				.cmp(&other.taxicab_distance_from_target())
		})
	}
}

impl std::cmp::PartialOrd for State {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

fn is_door_opened(character: char) -> bool {
	character > 'a' && character < 'g'
}

fn get_doors_state(passcode: &str, path: &str) -> HashMap<char, bool> {
	let hashed = md5_digest_to_hex(md5(&(String::from(passcode) + path)));
	let hashed = &hashed[..4].chars().collect::<Vec<char>>();
	let mut result = HashMap::new();
	for (i, code) in CODES.iter().enumerate() {
		result.insert(*code, is_door_opened(hashed[i]));
	}
	result
}

fn is_position_valid(position: &Position) -> bool {
	position.x < TARGET.x + 1 && position.y < TARGET.y + 1
}

fn new_positions(
	current_position: &Position,
	doors_state: HashMap<char, bool>,
) -> HashMap<char, Position> {
	let direction_offsets = MOVEMENT_OFFSETS
		.iter()
		.copied()
		.collect::<HashMap<char, (i32, i32)>>();
	let mut result = HashMap::new();
	for (direction, state) in doors_state {
		if !state {
			continue;
		}

		let (offset_x, offset_y) = *direction_offsets.get(&direction).unwrap();
		if (offset_x < 0 && current_position.x < 1) || (offset_y < 0 && current_position.y < 1) {
			continue;
		}
		let new_position = Position {
			x: if offset_x < 0 {
				current_position.x - (-offset_x as u32)
			} else {
				current_position.x + offset_x as u32
			},
			y: if offset_y < 0 {
				current_position.y - (-offset_y as u32)
			} else {
				current_position.y + offset_y as u32
			},
		};
		if is_position_valid(&new_position) {
			result.insert(direction, new_position);
		}
	}
	result
}

fn find_shortest_path(passcode: &str) -> String {
	let mut queue = BinaryHeap::new();
	let initial_state = State {
		path: String::new(),
		position: Position::origin(),
	};
	queue.push(initial_state);

	let mut shortest = Option::<String>::None;
	while let Some(state) = queue.pop() {
		// check whether the target has been reached
		if state.position == TARGET {
			shortest = Some(match shortest {
				Some(shortest) => {
					if state.path.len() < shortest.len() {
						state.path
					} else {
						shortest
					}
				}
				None => state.path,
			});
			continue;
		}
		// skip too long paths
		if shortest.is_some() && shortest.as_ref().unwrap().len() < state.path.len() {
			continue;
		}
		// visit new paths
		let doors_state = get_doors_state(passcode, &state.path);
		for (direction, new_position) in new_positions(&state.position, doors_state) {
			let new_state = State {
				path: format!("{}{}", state.path, direction),
				position: new_position,
			};
			queue.push(new_state);
		}
	}
	shortest.unwrap()
}

fn find_longest_path_length(passcode: &str) -> usize {
	let mut queue = BinaryHeap::new();
	let initial_state = State {
		path: String::new(),
		position: Position::origin(),
	};
	queue.push(initial_state);

	let mut longest = Option::<String>::None;
	while let Some(state) = queue.pop() {
		// check whether the target has been reached
		if state.position == TARGET {
			longest = Some(match longest {
				Some(longest) => {
					if state.path.len() > longest.len() {
						state.path
					} else {
						longest
					}
				}
				None => state.path,
			});
			continue;
		}
		// skip too long paths
		if longest.is_some() && longest.as_ref().unwrap().len() > state.path.len() {
			continue;
		}
		// visit new paths
		let doors_state = get_doors_state(passcode, &state.path);
		for (direction, new_position) in new_positions(&state.position, doors_state) {
			let new_state = State {
				path: format!("{}{}", state.path, direction),
				position: new_position,
			};
			queue.push(new_state);
		}
	}
	longest.unwrap().len()
}

fn part_1(passcode: &str) -> String {
	find_shortest_path(passcode)
}

fn part_2(passcode: &str) -> usize {
	find_longest_path_length(passcode)
}

fn main() -> aoc_utils::Result {
	let mut lines = aoc_utils::input::read_lines()?;
	let passcode = lines.next().expect("could not get first line")?;
	let shortest_path = part_1(&passcode);
	println!("The shortest path is: {}", aoc_utils::output::highlight(shortest_path));

	let longest_path_length = part_2(&passcode);
	println!("The longest path is: {}", aoc_utils::output::highlight(longest_path_length));

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{find_longest_path_length, find_shortest_path};

	#[test]
	fn test_find_shortest_path() {
		assert_eq!(find_shortest_path("ihgpwlah"), String::from("DDRRRD"));
		assert_eq!(find_shortest_path("kglvqrro"), String::from("DDUDRLRRUDRD"));
		assert_eq!(
			find_shortest_path("ulqzkmiv"),
			String::from("DRURDRUDDLLDLUURRDULRLDUUDDDRR")
		);
	}

	#[test]
	#[ignore]
	fn test_find_longest_path() {
		assert_eq!(find_longest_path_length("ihgpwlah"), 370);
		assert_eq!(find_longest_path_length("kglvqrro"), 492);
		assert_eq!(find_longest_path_length("ulqzkmiv"), 830);
	}
}
