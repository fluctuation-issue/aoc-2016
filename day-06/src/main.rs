use std::collections::HashMap;

fn part_1(lines: aoc_utils::Lines) -> aoc_utils::Result<String> {
	let mut letters_counters = Vec::new();
	for line in lines {
		let line = line?;
		for (character_index, character) in line.chars().enumerate() {
			if character_index + 1 > letters_counters.len() {
				letters_counters.push(HashMap::new());
			}
			match letters_counters[character_index].get_mut(&character) {
				Some(counts) => *counts += 1,
				None => { letters_counters[character_index].insert(character, 1); }
			}
		}
	}

	let message = letters_counters.into_iter().map(|letters_counter| {
		let letters_counter = letters_counter.into_iter().collect::<Vec<(char, i32)>>();
		let max = letters_counter.iter().max_by(|a, b| a.1.cmp(&b.1)).expect("could not find max letter");
		max.0
	}).collect::<String>();
	Ok(message)
}

fn part_2(lines: aoc_utils::Lines) -> aoc_utils::Result<String> {
	let mut letters_counters = Vec::new();
	for line in lines {
		let line = line?;
		for (character_index, character) in line.chars().enumerate() {
			if character_index + 1 > letters_counters.len() {
				letters_counters.push(HashMap::new());
			}
			match letters_counters[character_index].get_mut(&character) {
				Some(counts) => *counts += 1,
				None => { letters_counters[character_index].insert(character, 1); }
			}
		}
	}

	let message = letters_counters.into_iter().map(|letters_counter| {
		let letters_counter = letters_counter.into_iter().collect::<Vec<(char, i32)>>();
		let min = letters_counter.iter().min_by(|a, b| a.1.cmp(&b.1)).expect("could not find max letter");
		min.0
	}).collect::<String>();
	Ok(message)
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let message = part_1(lines)?;
	println!("message is: {}", aoc_utils::output::highlight(message));
	let lines = aoc_utils::input::read_lines()?;
	let message = part_2(lines)?;
	println!("message is: {}", aoc_utils::output::highlight(message));
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{part_1};

	#[test]
	fn test_example_part_1() {
		aoc_utils::test::assert_solution_from_example(part_1, aoc_utils::test::ExampleInputFilePath::Default, "easter".into()).expect("could not parse example");
	}
}
