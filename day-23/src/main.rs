use std::str::FromStr;

use assembunny::{Instruction,Register};

use day_23::Emulator;

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let instructions = lines.map(|line| {
		println!("{:?}", line);
		Ok(Instruction::from_str(&line?)?)
	}).collect::<aoc_utils::Result<Vec<Instruction>>>()?;

	let mut emulator = Emulator::from_instructions(&instructions);
	emulator.set_register(&Register('a'), 7);
	emulator.execute();
	let register_value_a = emulator.get_registers().get(&'a').unwrap();
	println!("register a: {}", register_value_a);

	Ok(())
}
