use day_21::{scramble, unscramble, ScrambleInstruction};
use std::str::FromStr;

fn main() -> aoc_utils::Result {
	const INITIAL: &str = "abcdefgh";

	let lines = aoc_utils::input::read_lines()?;
	let instructions = lines
		.map(|line| Ok(ScrambleInstruction::from_str(&line?).unwrap()))
		.collect::<aoc_utils::Result<Vec<ScrambleInstruction>>>()?;

	let scrambled = scramble(INITIAL, &instructions);
	println!("Password is: {}", aoc_utils::output::highlight(scrambled));

	let unscrambled = unscramble("fbgdceah", &instructions);
	println!("Password is actually: {}", aoc_utils::output::highlight(unscrambled));

	Ok(())
}
