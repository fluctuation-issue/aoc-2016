use std::collections::HashSet;

#[derive(Eq, PartialEq, Hash, Clone)]
struct Coordinates {
	x: i32,
	y: i32,
}

impl Coordinates {
	pub fn origin() -> Self {
		Self { x: 0, y: 0 }
	}

	pub fn taxicab_distance_to(&self, other: &Self) -> i32 {
		(self.x - other.x).abs() + (self.y - other.y).abs()
	}
}

impl Default for Coordinates {
	fn default() -> Self {
		Self::origin()
	}
}

enum Direction {
	Right,
	Left,
}

struct Instruction {
	direction: Direction,
	amount: i32,
}

enum Orientation {
	North,
	South,
	East,
	West,
}

impl Orientation {
	fn changing_direction(&self, direction: &Direction) -> Self {
		match direction {
			Direction::Right => match self {
				Self::North => Self::East,
				Self::East => Self::South,
				Self::South => Self::West,
				Self::West => Self::North,
			},
			Direction::Left => match self {
				Self::North => Self::West,
				Self::West => Self::South,
				Self::South => Self::East,
				Self::East => Self::North,
			},
		}
	}
}

struct Walker {
	coordinates: Coordinates,
	orientation: Orientation,
}

impl Walker {
	fn new() -> Self {
		Self {
			coordinates: Coordinates::origin(),
			orientation: Orientation::North,
		}
	}

	fn follow_instructions(&mut self, instructions: &[Instruction]) {
		for instruction in instructions {
			self.follow_instruction(instruction);
		}
	}

	fn follow_instruction(&mut self, instruction: &Instruction) {
		self.orientation = self.orientation.changing_direction(&instruction.direction);
		let movement = match self.orientation {
			Orientation::North => Coordinates {
				x: 0,
				y: instruction.amount,
			},
			Orientation::South => Coordinates {
				x: 0,
				y: -instruction.amount,
			},
			Orientation::East => Coordinates {
				x: instruction.amount,
				y: 0,
			},
			Orientation::West => Coordinates {
				x: -instruction.amount,
				y: 0,
			},
		};
		self.coordinates.x += movement.x;
		self.coordinates.y += movement.y;
	}

	fn get_coordinates(&self) -> &Coordinates {
		&self.coordinates
	}
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let instructions = parse_instructions(lines)?;

	let easter_bunny_headquarters_distance = part_1(&instructions);
	println!(
		"Easter bunny HQ appears to be {} blocks away.",
		aoc_utils::output::highlight(easter_bunny_headquarters_distance)
	);
	let easter_bunny_headquarters_distance = part_2(&instructions);
	println!(
		"Easter bunny HQ is actually {} blocks away.",
		aoc_utils::output::highlight(easter_bunny_headquarters_distance)
	);
	Ok(())
}

fn part_1(instructions: &[Instruction]) -> i32 {
	let mut walker = Walker::new();
	walker.follow_instructions(instructions);
	walker
		.get_coordinates()
		.taxicab_distance_to(&Coordinates::origin())
}

fn get_walking_coordinates(from: &Coordinates, to: &Coordinates) -> Vec<Coordinates> {
	if from.x < to.x {
		(from.x + 1..=to.x)
			.map(|x| Coordinates { x, y: from.y })
			.collect()
	} else if from.x > to.x {
		(to.x..from.x)
			.rev()
			.map(|x| Coordinates { x, y: from.y })
			.collect()
	} else if from.y < to.y {
		(from.y + 1..=to.y)
			.map(|y| Coordinates { x: from.x, y })
			.collect()
	} else {
		(to.y..from.y)
			.rev()
			.map(|y| Coordinates { x: from.x, y })
			.collect()
	}
}

fn first_coordinates_visited(instructions: &[Instruction]) -> Coordinates {
	let mut walker = Walker::new();
	let mut visited_coordinates = HashSet::new();
	let mut previous_coordinates = walker.get_coordinates().clone();
	visited_coordinates.insert(walker.get_coordinates().clone());
	for instruction in instructions {
		walker.follow_instruction(instruction);
		let new_coordinates = walker.get_coordinates();

		for coordinates in get_walking_coordinates(&previous_coordinates, new_coordinates) {
			if visited_coordinates.contains(&coordinates) {
				return coordinates;
			} else {
				visited_coordinates.insert(coordinates);
			}
		}

		previous_coordinates = new_coordinates.clone();
	}
	walker.get_coordinates().clone()
}

fn part_2(instructions: &[Instruction]) -> i32 {
	first_coordinates_visited(instructions).taxicab_distance_to(&Coordinates::origin())
}

fn parse_instructions(mut lines: aoc_utils::Lines) -> aoc_utils::Result<Vec<Instruction>> {
	Ok(lines
		.next()
		.expect("instructions not provided")?
		.split(',')
		.map(|instruction_text| {
			let instruction_text = instruction_text.trim();
			if instruction_text.is_empty() {
				panic!("invalid instruction");
			}
			let direction = match instruction_text.chars().next().unwrap() {
				'R' => Direction::Right,
				'L' => Direction::Left,
				_ => panic!("invalid direction"),
			};
			let amount = instruction_text[1..]
				.trim()
				.parse::<i32>()
				.expect("invalid amount");
			Instruction { direction, amount }
		})
		.collect())
}

#[cfg(test)]
mod tests {
	use super::{first_coordinates_visited, Coordinates, Direction, Instruction, Walker};

	#[test]
	fn test_walker_1() {
		let instructions = vec![
			Instruction {
				direction: Direction::Right,
				amount: 2,
			},
			Instruction {
				direction: Direction::Left,
				amount: 3,
			},
		];
		let mut walker = Walker::new();
		walker.follow_instructions(&instructions);
		let coordinates = walker.get_coordinates();
		assert_eq!(coordinates.x, 2);
		assert_eq!(coordinates.y, 3);
		assert_eq!(coordinates.taxicab_distance_to(&Coordinates::origin()), 5);
	}

	#[test]
	fn test_walker_2() {
		let instructions = vec![
			Instruction {
				direction: Direction::Right,
				amount: 2,
			},
			Instruction {
				direction: Direction::Right,
				amount: 2,
			},
			Instruction {
				direction: Direction::Right,
				amount: 2,
			},
		];
		let mut walker = Walker::new();
		walker.follow_instructions(&instructions);
		let coordinates = walker.get_coordinates();
		assert_eq!(coordinates.x, 0);
		assert_eq!(coordinates.y, -2);
		assert_eq!(coordinates.taxicab_distance_to(&Coordinates::origin()), 2);
	}

	#[test]
	fn test_first_coordinates_visited() {
		let instructions = vec![
			Instruction {
				direction: Direction::Right,
				amount: 8,
			},
			Instruction {
				direction: Direction::Right,
				amount: 4,
			},
			Instruction {
				direction: Direction::Right,
				amount: 4,
			},
			Instruction {
				direction: Direction::Right,
				amount: 8,
			},
		];
		let intersection = first_coordinates_visited(&instructions);
		assert_eq!(intersection.x, 4);
		assert_eq!(intersection.y, 0);
	}
}
