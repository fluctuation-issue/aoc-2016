fn generate_data(input: &str) -> String {
	let reversed = input.chars().rev().map(|character| match character {
		'0' => '1',
		'1' => '0',
		_ => character
	}).collect::<String>();
	String::from(input) + "0" + &reversed
}

fn generate_checksum(input: &str) -> String {
	fn helper(input: &str) -> String {
		let mut result = String::new();
		for chars in input.as_bytes().chunks(2) {
			if chars[0] == chars[1] {
				result += "1";
			} else {
				result += "0";
			}
		}
		result
	}
	let mut result = helper(input);
	while result.len() % 2 == 0 {
		result = helper(&result);
	}
	result
}

fn fill_disk(length: usize, initial_state: &str) -> String {
	let mut disk = String::from(initial_state);
	while disk.len() < length {
		disk = generate_data(&disk);
	}
	let disk = &disk[..length];
	generate_checksum(disk)
}

fn main() -> aoc_utils::Result {
	let input = aoc_utils::input::read_lines()?.next().expect("need at least one line to continue")?;
	let disk_checksum = fill_disk(272, &input);
	println!("generated disk checksum is: {}", aoc_utils::output::highlight(disk_checksum));

	let disk_checksum = fill_disk(35651584, &input);
	println!("generated longer disk checksum is: {}", aoc_utils::output::highlight(disk_checksum));
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{generate_data,generate_checksum,fill_disk};

	#[test]
	fn test_generated_data() {
		assert_eq!(generate_data("1"), String::from("100"));
		assert_eq!(generate_data("0"), String::from("001"));
		assert_eq!(generate_data("11111"), String::from("11111000000"));
		assert_eq!(generate_data("111100001010"), String::from("1111000010100101011110000"));
	}

	#[test]
	fn test_generated_checksum() {
		assert_eq!(generate_checksum("110010110100"), "100");
	}

	#[test]
	fn test_fill_disk() {
		assert_eq!(fill_disk(20, "10000"), "01100");
	}
}
