use std::str::FromStr;
use std::rc::Rc;
use std::cell::RefCell;

use assembunny::{Instruction,Register};
use day_25::{Emulator,EmulatorWriter};

struct CheckAlternatingWriter {
	previous: i32,
	previous_is_valid: Rc<RefCell<bool>>,
	alternate_count: Rc<RefCell<usize>>,
}

impl EmulatorWriter for CheckAlternatingWriter {
	fn output(&mut self, value: i32) {
		if (value == 0 || value == 1) && self.previous != value {
			self.previous = value;
			*self.alternate_count.borrow_mut() += 1;
		} else {
			self.previous = 1;
			*self.previous_is_valid.borrow_mut() = false;
		}
	}
}

impl CheckAlternatingWriter {
	fn new(previous_is_valid: &Rc<RefCell<bool>>, alternate_count: &Rc<RefCell<usize>>) -> Self {
		Self { previous: 1, previous_is_valid: Rc::clone(previous_is_valid), alternate_count: Rc::clone(alternate_count) }
	}
}

fn main() -> aoc_utils::Result {
	const ALTERNATING_CHECK_LENGTH: usize = 50;

	let lines = aoc_utils::input::read_lines()?;
	let instructions = lines.map(|line| Ok(Instruction::from_str(&line?)?)).collect::<aoc_utils::Result<Vec<_>>>()?;

	let previous_is_valid = Rc::new(RefCell::new(true));
	let current_alternating_count = Rc::new(RefCell::new(0));
	let writer = CheckAlternatingWriter::new(&previous_is_valid, &current_alternating_count);
	let mut current_start_a = 0;
	let mut emulator = Emulator::new(&instructions, writer);

	while *current_alternating_count.borrow() < ALTERNATING_CHECK_LENGTH {
		emulator.set_register(&Register('a'), current_start_a);
		let mut steps = 0;
		while *previous_is_valid.borrow() && *current_alternating_count.borrow() < ALTERNATING_CHECK_LENGTH {
			steps += 1;
			emulator.step();
		}
		eprintln!("starting with register a at {} did not alternate, in {} steps.", current_start_a, steps);
		emulator.reset();
		if !*previous_is_valid.borrow() {
			*current_alternating_count.borrow_mut() = 0;
			*previous_is_valid.borrow_mut() = true;
			current_start_a += 1;
		}
	}
	println!("must start with register a {}", aoc_utils::output::highlight(current_start_a));

	Ok(())
}
