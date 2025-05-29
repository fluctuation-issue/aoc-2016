use std::collections::HashMap;

#[derive(Clone)]
enum CodeCharacter {
	Letter(char),
	Digit(u8)
}

struct Code {
	characters: Vec<CodeCharacter>
}

impl Code {
	fn new() -> Self {
		Self { characters: Vec::new() }
	}

	fn push(&mut self, character: &CodeCharacter) {
		self.characters.push(character.clone())
	}
}

impl Default for Code {
	fn default() -> Self {
		Self::new()
	}
}

impl std::fmt::Display for Code {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for character in &self.characters {
			match character {
				CodeCharacter::Letter(letter) => write!(f, "{}", letter)?,
				CodeCharacter::Digit(digit) => write!(f, "{}", digit)?,
			}
		}
		Ok(())
	}
}

#[derive(Eq,PartialEq,Hash)]
struct Coordinates {
	x: i32,
	y: i32,
}

enum Movement {
	Up,
	Down,
	Right,
	Left,
}

#[derive(Debug)]
enum MovementParseError {
	UnknownMovement,
}

impl std::fmt::Display for MovementParseError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::UnknownMovement => write!(f, "movement is not recognized"),
		}
	}
}

impl std::error::Error for MovementParseError {}

impl std::convert::TryFrom<char> for Movement {
	type Error = MovementParseError;
	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			'U' => Ok(Self::Up),
			'D' => Ok(Self::Down),
			'R' => Ok(Self::Right),
			'L' => Ok(Self::Left),
			_ => Err(Self::Error::UnknownMovement),
		}
	}
}

struct Keypad {
	buttons: HashMap<Coordinates, CodeCharacter>,
	position: Coordinates,
}

impl Keypad {
	fn new_with_layout(buttons: HashMap<Coordinates, CodeCharacter>) -> Self {
		Self { buttons, position: Coordinates { x: 0, y: 0 } }
	}

	fn standard_lock() -> Self {
		let mut buttons = HashMap::new();
		buttons.insert(Coordinates { x: -1, y:  1 }, CodeCharacter::Digit(1));
		buttons.insert(Coordinates { x:  0, y:  1 }, CodeCharacter::Digit(2));
		buttons.insert(Coordinates { x:  1, y:  1 }, CodeCharacter::Digit(3));
		buttons.insert(Coordinates { x: -1, y:  0 }, CodeCharacter::Digit(4));
		buttons.insert(Coordinates { x:  0, y:  0 }, CodeCharacter::Digit(5));
		buttons.insert(Coordinates { x:  1, y:  0 }, CodeCharacter::Digit(6));
		buttons.insert(Coordinates { x: -1, y: -1 }, CodeCharacter::Digit(7));
		buttons.insert(Coordinates { x:  0, y: -1 }, CodeCharacter::Digit(8));
		buttons.insert(Coordinates { x:  1, y: -1 }, CodeCharacter::Digit(9));
		Self::new_with_layout(buttons)
	}

	fn bathroom_lock() -> Self {
		//     1
		//   2 3 4
		// 5 6 7 8 9
		//   A B C
		//     D
		let mut buttons = HashMap::new();
		buttons.insert(Coordinates { x:  2, y:  2 }, CodeCharacter::Digit(1));

		buttons.insert(Coordinates { x:  1, y:  1 }, CodeCharacter::Digit(2));
		buttons.insert(Coordinates { x:  2, y:  1 }, CodeCharacter::Digit(3));
		buttons.insert(Coordinates { x:  3, y:  1 }, CodeCharacter::Digit(4));

		buttons.insert(Coordinates { x:  0, y:  0 }, CodeCharacter::Digit(5));
		buttons.insert(Coordinates { x:  1, y:  0 }, CodeCharacter::Digit(6));
		buttons.insert(Coordinates { x:  2, y:  0 }, CodeCharacter::Digit(7));
		buttons.insert(Coordinates { x:  3, y:  0 }, CodeCharacter::Digit(8));
		buttons.insert(Coordinates { x:  4, y:  0 }, CodeCharacter::Digit(9));

		buttons.insert(Coordinates { x:  1, y: -1 }, CodeCharacter::Letter('A'));
		buttons.insert(Coordinates { x:  2, y: -1 }, CodeCharacter::Letter('B'));
		buttons.insert(Coordinates { x:  3, y: -1 }, CodeCharacter::Letter('C'));

		buttons.insert(Coordinates { x:  2, y: -2 }, CodeCharacter::Letter('D'));

		Self::new_with_layout(buttons)
	}

	fn get_current_button(&self) -> CodeCharacter {
		self.buttons.get(&self.position).unwrap().clone()
	}

	fn attempt_to_move(&mut self, movement: &Movement) {
		let target = match movement {
			Movement::Up    => Coordinates { x: self.position.x, y: self.position.y + 1 },
			Movement::Down  => Coordinates { x: self.position.x, y: self.position.y - 1 },
			Movement::Right => Coordinates { x: self.position.x + 1, y: self.position.y },
			Movement::Left  => Coordinates { x: self.position.x - 1, y: self.position.y },
		};
		if self.buttons.contains_key(&target) {
			self.position = target;
		}
	}
}

fn parse_movement_groups(lines: aoc_utils::Lines) -> aoc_utils::Result<Vec<Vec<Movement>>> {
	lines.map(|line| {
		let line = line?;
		let movements = line.chars().map(Movement::try_from).collect::<Result<Vec<Movement>,_>>()?;
		Ok(movements)
	}).collect()
}

fn get_code_for_lock<M: AsRef<[Movement]>>(mut keypad: Keypad, movement_groups: &[M]) -> String {
	let mut code = Code::new();
	for movements in movement_groups {
		for movement in movements.as_ref() {
			keypad.attempt_to_move(movement);
		}
		let code_character = keypad.get_current_button();
		code.push(&code_character);
	}
	code.to_string()
}

fn part_1<M: AsRef<[Movement]>>(movement_groups: &[M]) -> String {
	get_code_for_lock(Keypad::standard_lock(), movement_groups)
}

fn part_2<M: AsRef<[Movement]>>(movement_groups: &[M]) -> String {
	get_code_for_lock(Keypad::bathroom_lock(), movement_groups)
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let movement_groups = parse_movement_groups(lines)?;
	let code = part_1(&movement_groups);
	println!("code is {}", aoc_utils::output::highlight(code));

	let code = part_2(&movement_groups);
	println!("bathroom code is {}", aoc_utils::output::highlight(code));
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{part_1,part_2,parse_movement_groups};

	#[test]
	fn test_example_part_1() {
		aoc_utils::test::assert_solution_from_example(|lines| Ok(part_1(&parse_movement_groups(lines)?)), aoc_utils::test::ExampleInputFilePath::Default, "1985".to_string()).expect("could not parse example");
	}

	#[test]
	fn test_example_part_2() {
		aoc_utils::test::assert_solution_from_example(|lines| Ok(part_2(&parse_movement_groups(lines)?)), aoc_utils::test::ExampleInputFilePath::Default, "5DB3".to_string()).expect("could not parse example");
	}
}
