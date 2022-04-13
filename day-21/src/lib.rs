pub fn scramble(input: &str, instructions: &[ScrambleInstruction]) -> String {
	perform_scramble_instructions(input, instructions, true)
}

fn perform_scramble_instructions(
	input: &str,
	instructions: &[ScrambleInstruction],
	scramble: bool,
) -> String {
	let mut result: Vec<char> = input.chars().collect();
	let mut buffer = vec![false; result.len()];
	for instruction in instructions {
		perform_scramble_instruction(&mut result, &mut buffer, instruction, scramble);
	}

	result.into_iter().collect()
}

fn perform_scramble_instruction(
	result: &mut Vec<char>,
	buffer: &mut Vec<bool>,
	instruction: &ScrambleInstruction,
	scramble: bool,
) {
	match instruction {
		ScrambleInstruction::SwapPositions(a, b) => {
			result.swap(*a, *b);
		}
		ScrambleInstruction::SwapLetters(a, b) => {
			for (index, character) in result.iter().enumerate() {
				buffer[index] = character == a;
			}
			for character in result.iter_mut() {
				if character == b {
					*character = *a;
				}
			}
			for (index, is_a) in buffer.iter().enumerate() {
				if *is_a {
					result[index] = *b;
				}
			}
		}
		ScrambleInstruction::RotateLeft(amount) => {
			rotate_left(result, *amount);
		}
		ScrambleInstruction::RotateRight(amount) => rotate_right(result, *amount),
		ScrambleInstruction::Rotate(letter) => {
			if scramble {
				let position = result
					.iter()
					.position(|character| character == letter)
					.unwrap();
				let amount = if position > 3 {
					position + 2
				} else {
					position + 1
				};
				let amount = amount % result.len();
				rotate_right(result, amount);
			} else {
				let final_position = result
					.iter()
					.position(|character| character == letter)
					.unwrap();
				let mut possible_start_positions = Vec::new();
				for i in 0..result.len() {
					let offset = i + 1 + if i > 3 { 1 } else { 0 };
					let new_position = (i + offset) % result.len();
					if new_position == final_position {
						possible_start_positions.push(i);
					}
				}

				if possible_start_positions.len() > 1 {
					panic!("several possibilities");
				}
				let start_index = possible_start_positions[0];
				if start_index < final_position {
					rotate_left(result, final_position - start_index);
				} else {
					rotate_right(result, start_index - final_position);
				}
			}
		}
		ScrambleInstruction::Reverse(start, end) => {
			let letters: Vec<char> = result.drain(*start..*end + 1).collect();
			for letter in letters {
				result.insert(*start, letter);
			}
		}
		ScrambleInstruction::Move(from, to) => {
			let letter = result.remove(*from);
			result.insert(*to, letter);
		}
	}
}

pub fn unscramble(input: &str, instructions: &[ScrambleInstruction]) -> String {
	let reversed_instructions = instructions
		.iter()
		.map(|instruction| match instruction {
			ScrambleInstruction::SwapPositions(a, b) => ScrambleInstruction::SwapPositions(*a, *b),
			ScrambleInstruction::SwapLetters(a, b) => ScrambleInstruction::SwapLetters(*a, *b),
			ScrambleInstruction::RotateLeft(amount) => ScrambleInstruction::RotateRight(*amount),
			ScrambleInstruction::RotateRight(amount) => ScrambleInstruction::RotateLeft(*amount),
			ScrambleInstruction::Reverse(a, b) => ScrambleInstruction::Reverse(*a, *b),
			ScrambleInstruction::Move(a, b) => ScrambleInstruction::Move(*b, *a),
			ScrambleInstruction::Rotate(letter) => ScrambleInstruction::Rotate(*letter),
		})
		.rev()
		.collect::<Vec<_>>();
	perform_scramble_instructions(input, &reversed_instructions, false)
}

fn rotate_left(target: &mut Vec<char>, amount: usize) {
	let removed: Vec<char> = target.drain(..amount).collect();
	target.extend(removed);
}

fn rotate_right(target: &mut Vec<char>, amount: usize) {
	let mut removed: Vec<char> = target.drain(target.len() - amount..).collect();
	while let Some(element) = removed.pop() {
		target.insert(0, element);
	}
}

#[derive(Debug)]
pub enum ParseScrambleInstructionError {
	LetterMissing,
	PositionMissing,
	InstructionUnknown,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseScrambleInstructionError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::PositionMissing => write!(f, "a positions is missing"),
			Self::LetterMissing => write!(f, "a letter is missing"),
			Self::InstructionUnknown => write!(f, "instruction is not known"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseScrambleInstructionError {}

pub enum ScrambleInstruction {
	SwapPositions(usize, usize),
	SwapLetters(char, char),
	RotateLeft(usize),
	RotateRight(usize),
	Rotate(char),
	Reverse(usize, usize),
	Move(usize, usize),
}

impl std::str::FromStr for ScrambleInstruction {
	type Err = ParseScrambleInstructionError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		if let Some(swap_positions_string) = string.strip_prefix("swap position") {
			let components = swap_positions_string
				.split("with position")
				.map(|component| component.trim().parse::<usize>())
				.collect::<Result<Vec<_>, std::num::ParseIntError>>()
				.map_err(Self::Err::ParseInt)?;
			if components.len() < 2 {
				Err(Self::Err::PositionMissing)
			} else {
				Ok(Self::SwapPositions(components[0], components[1]))
			}
		} else if let Some(swap_letters_string) = string.strip_prefix("swap letter") {
			let components = swap_letters_string
				.split("with letter")
				.filter_map(|component| component.trim().chars().next())
				.collect::<Vec<_>>();
			if components.len() < 2 {
				Err(Self::Err::LetterMissing)
			} else {
				Ok(Self::SwapLetters(components[0], components[1]))
			}
		} else if let Some(rotate_left_string) = string.strip_prefix("rotate left") {
			let amount = rotate_left_string
				.replace("steps", "")
				.replace("step", "")
				.trim()
				.parse::<usize>()
				.map_err(Self::Err::ParseInt)?;
			Ok(Self::RotateLeft(amount))
		} else if let Some(rotate_right_string) = string.strip_prefix("rotate right") {
			let amount = rotate_right_string
				.replace("steps", "")
				.replace("step", "")
				.trim()
				.parse::<usize>()
				.map_err(Self::Err::ParseInt)?;
			Ok(Self::RotateRight(amount))
		} else if let Some(rotate_string) =
			string.strip_prefix("rotate based on position of letter")
		{
			match rotate_string.trim().chars().next() {
				None => Err(Self::Err::LetterMissing),
				Some(letter) => Ok(Self::Rotate(letter))
			}
		} else if let Some(reverse_string) = string.strip_prefix("reverse positions") {
			let components = reverse_string
				.split("through")
				.map(|component| component.trim().parse::<usize>())
				.collect::<Result<Vec<_>, std::num::ParseIntError>>()
				.map_err(Self::Err::ParseInt)?;
			if components.len() < 2 {
				Err(Self::Err::PositionMissing)
			} else {
				Ok(Self::Reverse(components[0], components[1]))
			}
		} else if let Some(move_string) = string.strip_prefix("move position") {
			let components = move_string
				.split("to position")
				.map(|component| component.trim().parse::<usize>())
				.collect::<Result<Vec<_>, std::num::ParseIntError>>()
				.map_err(Self::Err::ParseInt)?;
			if components.len() < 2 {
				Err(Self::Err::PositionMissing)
			} else {
				Ok(Self::Move(components[0], components[1]))
			}
		} else {
			Err(Self::Err::InstructionUnknown)
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{scramble, ScrambleInstruction};

	#[test]
	fn test_scrambler() {
		assert_eq!(
			scramble("abcde", &[ScrambleInstruction::SwapPositions(4, 0),]),
			String::from("ebcda")
		);
		assert_eq!(
			scramble(
				"abcde",
				&[
					ScrambleInstruction::SwapPositions(4, 0),
					ScrambleInstruction::SwapLetters('d', 'b'),
				]
			),
			String::from("edcba")
		);
		assert_eq!(
			scramble(
				"abcde",
				&[
					ScrambleInstruction::SwapPositions(4, 0),
					ScrambleInstruction::SwapLetters('d', 'b'),
					ScrambleInstruction::Reverse(0, 4),
				]
			),
			String::from("abcde")
		);
		assert_eq!(
			scramble(
				"abcde",
				&[
					ScrambleInstruction::SwapPositions(4, 0),
					ScrambleInstruction::SwapLetters('d', 'b'),
					ScrambleInstruction::Reverse(0, 4),
					ScrambleInstruction::RotateLeft(1),
				]
			),
			String::from("bcdea")
		);
		assert_eq!(
			scramble(
				"abcde",
				&[
					ScrambleInstruction::SwapPositions(4, 0),
					ScrambleInstruction::SwapLetters('d', 'b'),
					ScrambleInstruction::Reverse(0, 4),
					ScrambleInstruction::RotateLeft(1),
					ScrambleInstruction::Move(1, 4),
				]
			),
			String::from("bdeac")
		);
		assert_eq!(
			scramble(
				"abcde",
				&[
					ScrambleInstruction::SwapPositions(4, 0),
					ScrambleInstruction::SwapLetters('d', 'b'),
					ScrambleInstruction::Reverse(0, 4),
					ScrambleInstruction::RotateLeft(1),
					ScrambleInstruction::Move(1, 4),
					ScrambleInstruction::Move(3, 0),
				]
			),
			String::from("abdec")
		);
		assert_eq!(
			scramble(
				"abcde",
				&[
					ScrambleInstruction::SwapPositions(4, 0),
					ScrambleInstruction::SwapLetters('d', 'b'),
					ScrambleInstruction::Reverse(0, 4),
					ScrambleInstruction::RotateLeft(1),
					ScrambleInstruction::Move(1, 4),
					ScrambleInstruction::Move(3, 0),
					ScrambleInstruction::Rotate('b'),
				]
			),
			String::from("ecabd")
		);
		assert_eq!(
			scramble(
				"abcde",
				&[
					ScrambleInstruction::SwapPositions(4, 0),
					ScrambleInstruction::SwapLetters('d', 'b'),
					ScrambleInstruction::Reverse(0, 4),
					ScrambleInstruction::RotateLeft(1),
					ScrambleInstruction::Move(1, 4),
					ScrambleInstruction::Move(3, 0),
					ScrambleInstruction::Rotate('b'),
					ScrambleInstruction::Rotate('d'),
				]
			),
			String::from("decab")
		);
	}
}
