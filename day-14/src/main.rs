use std::collections::VecDeque;

use md5::{md5,md5_digest_to_hex};

const TARGET_PAD_KEYS_COUNT: usize = 64;
const FIVE_LETTERS_SUFFIX_SPAN: u32 = 1000;

fn get_n_of_a_kind(word: &str, n: usize) -> Option<char> {
	let mut last_letter = Option::None;
	let mut last_count = 0;
	for letter in word.chars() {
		if Some(letter) == last_letter {
			last_count += 1;
		} else {
			last_count = 1;
		}
		last_letter = Some(letter);
		if last_count == n {
			return last_letter;
		}
	}
	None
}

fn get_triple(word: &str) -> Option<char> {
	get_n_of_a_kind(word, 3)
}

fn has_n_times_in_a_row(word: &str, n: usize, target_letter: char) -> bool {
	let mut last_letter = Option::None;
	let mut last_count = 0;
	for letter in word.chars() {
		if Some(letter) == last_letter {
			last_count += 1;
		} else {
			last_count = 1;
		}
		last_letter = Some(letter);
		if last_letter == Some(target_letter) && last_count == n {
			return true
		}
	}
	false
}

fn any_has_letter_five_in_a_row<'a, I: std::iter::Iterator<Item=&'a String>>(mut digests: I, letter: char) -> bool {
	digests.any(|digest| has_n_times_in_a_row(digest, 5, letter))
}

fn compute_pad_keys<D: Fn(&str, u32) -> String>(number_of_pad_keys: usize, salt: &str, digest_maker: D) -> Vec<u32> {
	let mut pad_keys = Vec::new();
	let mut suffix = 1;
	let mut buffer_digests = VecDeque::with_capacity(FIVE_LETTERS_SUFFIX_SPAN as usize);
	for buffer_suffix in 1..=FIVE_LETTERS_SUFFIX_SPAN {
		buffer_digests.push_back(digest_maker(salt, buffer_suffix));
	}

	while pad_keys.len() < number_of_pad_keys {
		let current_digest = digest_maker(salt, suffix);
		buffer_digests.push_back(digest_maker(salt, suffix + FIVE_LETTERS_SUFFIX_SPAN));
		buffer_digests.pop_front();

		if let Some(triple_letter) = get_triple(&current_digest) {
			if any_has_letter_five_in_a_row(buffer_digests.iter(), triple_letter) {
				eprintln!("\x1b[1A\x1b[K pad keys len: {} / current digest: {} / index: {} / letter: {}", pad_keys.len(), current_digest, suffix, triple_letter);
				pad_keys.push(suffix);
			} else {
				eprintln!("\x1b[1A\x1b[K pad keys len: {} / current digest: {} / index: {}", pad_keys.len(), current_digest, suffix);
			}

		}
		suffix += 1;
	}

	pad_keys
}

fn make_digest(salt: &str, suffix: u32) -> String {
	let digest = md5(&format!("{}{}", salt, suffix));
	md5_digest_to_hex(digest)
}
fn make_extended_digest(prefix: &str, suffix: u32) -> String {
	let mut result = make_digest(prefix, suffix);
	for _ in 0..2016 {
		result = md5_digest_to_hex(md5(&result));
	}
	result
}

fn part_1(salt: &str) -> u32 {
	compute_pad_keys(TARGET_PAD_KEYS_COUNT, salt, make_digest).pop().unwrap()
}

fn part_2(salt: &str) -> u32 {
	compute_pad_keys(TARGET_PAD_KEYS_COUNT, salt, make_extended_digest).pop().unwrap()
}

fn main() -> aoc_utils::Result {
	let mut lines = aoc_utils::input::read_lines()?;
	let salt = lines.next().expect("could not read first line")?;
	let suffix = part_1(&salt);
	println!("One-time pad key is produced at index: {}", aoc_utils::output::highlight(suffix));

	let suffix = part_2(&salt);
	println!("One-time pad key using extending is produced at index: {}", aoc_utils::output::highlight(suffix));

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{part_1, part_2};

	#[test] #[ignore]
	fn test_part_1() {
		assert_eq!(part_1("abc"), 22728);
	}

	#[test] #[ignore]
	fn test_part_2() {
		assert_eq!(part_2("abc"), 22551);
	}
}
