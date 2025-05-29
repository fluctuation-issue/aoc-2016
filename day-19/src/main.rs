use std::collections::VecDeque;

struct Elf {
	number: u32,
	presents: u32,
}

fn find_elf_taking_all_presents(elves_count: u32) -> u32 {
	fn helper(elfs: &mut Vec<Elf>) {
		let odd_last = if elfs.len() % 2 == 1 {
			elfs.pop()
		} else {
			None
		};
		let half = elfs.len() / 2;
		for i in 0..half {
			elfs[i].number = elfs[2*i].number;
			elfs[i].presents = elfs[2*i].presents + elfs[2*i+1].presents;
		}
		elfs.truncate(half);
		if let Some(mut last) = odd_last {
			let first = elfs.remove(0);
			last.presents += first.presents;
			elfs.push(last);
		}
	}

	let mut elfs = Vec::new();
	for i in 0..elves_count {
		elfs.push(Elf { number: i+1, presents: 1 });
	}

	while elfs.len() > 1 {
		helper(&mut elfs);
	}

	elfs[0].number
}

fn find_elf_taking_all_presents_across(elves_count: u32) -> u32 {
	let mut low = VecDeque::new();
	let mut high = VecDeque::new();
	for i in 0..elves_count/2 {
		low.push_back(i+1);
	}
	for i in elves_count/2..elves_count {
		high.push_back(i+1);
	}

	while low.len() + high.len() > 1 {
		if low.len() > high.len() {
			low.pop_back();
		} else {
			high.pop_front();
		}

		if let Some(v) = high.pop_front() {
			low.push_back(v);
		}
		if let Some(v) = low.pop_front() {
			high.push_back(v);
		}
	}
	if low.is_empty() { high[0] } else { low[0] }
}

fn main() -> aoc_utils::Result {
	let mut lines = aoc_utils::input::read_lines()?;
	let number_of_elves = lines.next().expect("could not read first line")?.parse::<u32>()?;

	let elf_number = find_elf_taking_all_presents(number_of_elves);
	println!("Elf with all presents is: {}", aoc_utils::output::highlight(elf_number));
	let elf_number = find_elf_taking_all_presents_across(number_of_elves);
	println!("Elf with all presents from across is: {}", aoc_utils::output::highlight(elf_number));

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{find_elf_taking_all_presents,find_elf_taking_all_presents_across};

	#[test]
	fn test_part_1() {
		assert_eq!(find_elf_taking_all_presents(5), 3);
	}

	#[test]
	fn test_part_2() {
		assert_eq!(find_elf_taking_all_presents_across(5), 2);
	}
}
