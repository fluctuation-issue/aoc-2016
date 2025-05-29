use day_11::{RadioactiveItem,RadioactiveItemKind,RadioactiveState,FLOORS,pick};

use std::collections::BinaryHeap;
use std::collections::HashSet;

fn generate_all_valid_states(state: &RadioactiveState) -> Vec<RadioactiveState> {
	let mut result = Vec::new();
	let current_elevator_position = state.get_elevator_position();
	if current_elevator_position > 0 {
		result.extend(generate_all_valid_states_going(state, current_elevator_position - 1));
	}
	if current_elevator_position < FLOORS - 1 {
		result.extend(generate_all_valid_states_going(state, current_elevator_position + 1));
	}
	result
}

fn generate_all_valid_states_going(state: &RadioactiveState, destination_floor: usize) -> Vec<RadioactiveState> {
	let start_floor = state.get_elevator_position();
	let start_items = &state.get_positions()[start_floor];
	let possible_picked_items = pick::pick_n_items(start_items, 1)
		.into_iter()
		.chain(pick::pick_n_items(start_items, 2))
		.collect::<Vec<_>>();
	let mut result = Vec::new();
	for picked_items in possible_picked_items {
		let mut new_start_items = start_items.iter().filter_map(|item| if picked_items.contains(&item) {
			None
		} else {
			Some(item.clone())
		}).collect::<Vec<_>>();
		new_start_items.sort();

		let mut new_destination_items = state.get_positions()[destination_floor]
			.iter().collect::<Vec<_>>();
		new_destination_items.extend(picked_items);
		new_destination_items.sort();
		let new_destination_items: Vec<_> = new_destination_items.into_iter().cloned().collect();
		if !is_generated_state_valid(&new_start_items, &new_destination_items) {
			continue
		}

		let mut new_positions = state.get_positions().clone();
		new_positions[start_floor] = new_start_items;
		new_positions[destination_floor] = new_destination_items;

		result.push(RadioactiveState::new(state.get_cost() + 1, new_positions, destination_floor));
	}
	result
}

fn is_generated_state_valid(new_start_items: &[RadioactiveItem], new_destination_items: &[RadioactiveItem]) -> bool {
	are_microchips_safe(new_start_items) && are_microchips_safe(new_destination_items)
}

fn are_microchips_safe(items: &[RadioactiveItem]) -> bool {
	let generators = items.iter().filter(|item| match item.kind {
		RadioactiveItemKind::Generator => true,
		RadioactiveItemKind::Chip => false,
	}).collect::<Vec<_>>();
	let has_generator = !generators.is_empty();
	if !has_generator {
		true
	} else {
		items.iter().all(|item| match item.kind {
			RadioactiveItemKind::Chip => generators.iter().any(|generator| generator.name == item.name),
			RadioactiveItemKind::Generator => true,
		})
	}
}

#[derive(Eq,PartialEq,Hash)]
struct HashedState {
	cost: usize,
	positions: [(usize, usize); FLOORS],
	elevator_position: usize
}

impl std::convert::From<&RadioactiveState> for HashedState {
	fn from(state: &RadioactiveState) -> Self {
		let mut positions: [(usize, usize); FLOORS] = Default::default();
		for (i, items) in state.get_positions().iter().enumerate() {
			positions[i] = items.iter().fold((0, 0), |acc, current| match current.kind {
				RadioactiveItemKind::Generator => (acc.0 + 1, acc.1),
				RadioactiveItemKind::Chip => (acc.0, acc.1 + 1),
			});
		}
		Self { cost: state.get_cost(), positions, elevator_position: state.get_elevator_position() }
	}
}

fn find_minimum_steps(radioactive_state: &RadioactiveState) -> usize {
	print!("\x1b[2J"); // clear screen
	let mut heap = BinaryHeap::new();
	heap.push(radioactive_state.clone());
	let mut minimum_steps = usize::MAX;
	let mut encountered = HashSet::new();
	let mut skipped = 0;
	while let Some(state) = heap.pop() {
		eprint!("\x1b[2J"); // clear screen
		eprint!("\x1b[1;1H"); // move to top left
		eprintln!("states: {} / skipped: {} / current cost: {} / current mean position: {} / current elevator position: {}", heap.len(), skipped, state.get_cost(), state.get_mean_position(), state.get_elevator_position());
		if state.get_cost() >= minimum_steps {
			continue
		}

		let hashed_state = HashedState::from(&state);

		if encountered.contains(&hashed_state) {
			skipped += 1;
			continue
		}
		if state.all_items_have_been_moved() {
			if state.get_cost() < minimum_steps {
				minimum_steps = state.get_cost();
				eprintln!("new minimum: {}", minimum_steps);
			}
			continue
		}

		for new_state in generate_all_valid_states(&state) {
			heap.push(new_state);
		}
		encountered.insert(hashed_state);
	}
	minimum_steps
}

fn part_1(radioactive_state: &RadioactiveState) -> usize {
	find_minimum_steps(radioactive_state)
}

fn part_2(radioactive_state: &RadioactiveState) -> usize {
	let mut new_positions: [Vec<RadioactiveItem>; FLOORS] = Default::default();
	for (i, positions) in radioactive_state.get_positions().iter().enumerate() {
		if i == 0 {
			new_positions[i] = positions.clone().into_iter().chain(vec![
				RadioactiveItem { kind: RadioactiveItemKind::Generator, name: String::from("elerium") },
				RadioactiveItem { kind: RadioactiveItemKind::Chip, name: String::from("elerium") },
				RadioactiveItem { kind: RadioactiveItemKind::Generator, name: String::from("dilithium") },
				RadioactiveItem { kind: RadioactiveItemKind::Chip, name: String::from("dilithium") },
			]).collect();
		} else {
			new_positions[i] = positions.clone();
		}
	}
	let radioactive_state = RadioactiveState::new(0, new_positions, 0);
	find_minimum_steps(&radioactive_state)
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let initial_state = RadioactiveState::try_from(lines)?;
	let minimum_steps = part_1(&initial_state);
	println!("At least {} steps are required to move microchips and generators.", aoc_utils::output::highlight(minimum_steps));
	let minimum_steps = part_2(&initial_state);
	println!("At least {} steps are required to move microchips and generators with the additional items.", aoc_utils::output::highlight(minimum_steps));
	Ok(())
}

#[cfg(test)]
mod tests {
	use day_11::RadioactiveState;
	use super::part_1;

	#[test]
	fn test_part_1() {
		aoc_utils::test::assert_solution_from_example(|lines| Ok(part_1(&RadioactiveState::try_from(lines)?)), aoc_utils::test::ExampleInputFilePath::Default, 11).expect("could not load example");
	}
}
