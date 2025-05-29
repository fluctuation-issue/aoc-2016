use std::str::FromStr;

use day_10::{FactoryRule,Factory};

fn part_1(rules: &[FactoryRule]) -> usize {
	let mut factory = Factory::new(rules);
	let mut target_bot_id = Option::None;
	while target_bot_id.is_none() {
		let chips = factory.get_bot_chips();
		for (bot_id, (chip_a, chip_b)) in chips {
			if let Some((chip_a, chip_b)) = chip_a.clone().zip(chip_b.clone()) {
				if (chip_a.0 == 61 && chip_b.0 == 17) || (chip_a.0 == 17 && chip_b.0 == 61) {
					target_bot_id = Some(*bot_id);
				}
			}
		}
		factory.process_handings();
	}
	target_bot_id.unwrap()
}

fn part_2(rules: &[FactoryRule]) -> usize {
	const REQUIRED_OUTPUTS: [usize; 3]  = [0, 1, 2];
	let mut factory = Factory::new(rules);
	while REQUIRED_OUTPUTS.iter().any(|output| !factory.get_bin_chips().contains_key(output)) {
		factory.process_handings();
	}
	REQUIRED_OUTPUTS.iter().map(|output| factory.get_bin_chips().get(output).unwrap().0).product()
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let rules = lines
		.map(|line| Ok(FactoryRule::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<FactoryRule>>>()?;

	let bot_id = part_1(&rules);
	println!("Bot id with when comparing chips 61 and 17: {}", aoc_utils::output::highlight(bot_id));

	let outputs_product = part_2(&rules);
	println!("Product of outputs 0, 1, and 2 is: {}", aoc_utils::output::highlight(outputs_product));
	Ok(())
}
