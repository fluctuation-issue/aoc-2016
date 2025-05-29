use std::str::FromStr;

use day_12::{Instruction,Computer,Register};

fn part_1(instructions: &[Instruction]) -> i32 {
	let mut computer = Computer::new();
	computer.load_program(instructions);
	computer.execute();
	*computer.get_registers().get(&'a').unwrap()
}

fn part_2(instructions: &[Instruction]) -> i32 {
	let mut computer = Computer::new();
	computer.load_program(instructions);
	computer.set_register(&Register('c'), 1);
	computer.execute();
	*computer.get_registers().get(&'a').unwrap()
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let instructions = lines
		.map(|line| Ok(Instruction::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<Instruction>>>()?;
	let register_a_value = part_1(&instructions);
	println!("After execution of instructions, register a is left with value: {}", aoc_utils::output::highlight(register_a_value));

	let register_a_value = part_2(&instructions);
	println!("After execution of instructions and replacing the register c with a value of 1, register a is left with value: {}", aoc_utils::output::highlight(register_a_value));
	Ok(())
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;
	use day_12::Instruction;
	use super::part_1;

	#[test]
	fn test_part_1() {
		aoc_utils::test::assert_solution_from_example(|lines| {
			let instructions = lines
				.map(|line| Ok(Instruction::from_str(&line?)?))
				.collect::<aoc_utils::Result<Vec<Instruction>>>()?;
			Ok(part_1(&instructions))
		}, aoc_utils::test::ExampleInputFilePath::Default, 42).expect("could not read example file");
	}
}
