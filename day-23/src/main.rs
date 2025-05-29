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
	let register_value_a = *emulator.get_registers().get(&'a').unwrap();
	println!("register a: {}", aoc_utils::output::highlight(register_value_a));

    let offset = register_value_a as u32 - fac(7);
    let safe_value = fac(12) + offset;
    println!("expected value to be safe: {}", aoc_utils::output::highlight(safe_value));

	Ok(())
}

fn fac(mut n: u32) -> u32 {
    let mut result = n;
    while n > 2 {
        n -= 1;
        result *= n;
    }
    result
}
