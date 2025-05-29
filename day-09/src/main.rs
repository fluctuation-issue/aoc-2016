fn decompress(message: &str) -> String {
	let message = message.split_whitespace().collect::<String>();
	let mut index = 0;
	let mut decompressed = String::new();
	while index < message.len() {
		match message[index..].find('(') {
			Some(open_parenthesis) => {
				let closing_parenthesis = match message[index+open_parenthesis..].find(')') {
					Some(position) => position,
					None => {
						decompressed += &message[index..index+open_parenthesis+1];
						index += open_parenthesis;
						continue
					},
				};

				let compression_marker = &message[index+open_parenthesis+1..index+open_parenthesis+closing_parenthesis];
				let compression_values = compression_marker.split('x').map(|string| string.parse::<u32>().expect("needs integer")).collect::<Vec<_>>();
				assert!(compression_values.len() == 2);

				let repeated_size = compression_values[0];
				let repetitions = compression_values[1];
				let repeated = &message[index+open_parenthesis+closing_parenthesis+1..index+open_parenthesis+closing_parenthesis+1+repeated_size as usize];

				decompressed += &message[index..index+open_parenthesis];
				for _ in 0..repetitions {
					decompressed += repeated;
				}

				index += open_parenthesis + closing_parenthesis + 1 + repeated_size as usize;
			},
			None => {
				decompressed += &message[index..];
				index = message.len();
			}
		}
	}
	decompressed
}

fn part_1(compressed: &str) -> usize {
	decompress(compressed).len()
}

fn get_length_compressed_v2(compressed: &str) -> usize {
	let message = compressed.split_whitespace().collect::<String>();
	let mut index = 0;
	let mut decompressed_length = 0;
	while index < message.len() {
		match message[index..].find('(') {
			Some(open_parenthesis) => {
				let closing_parenthesis = match message[index+open_parenthesis..].find(')') {
					Some(position) => position,
					None => {
						decompressed_length += open_parenthesis;
						index += open_parenthesis;
						continue
					},
				};

				let compression_marker = &message[index+open_parenthesis+1..index+open_parenthesis+closing_parenthesis];
				let compression_values = compression_marker.split('x').map(|string| string.parse::<usize>().expect("needs integer")).collect::<Vec<_>>();
				assert!(compression_values.len() == 2);

				let repeated_size = compression_values[0];
				let repetitions = compression_values[1];

				decompressed_length += open_parenthesis;
				let repeated = &message[index+open_parenthesis+closing_parenthesis+1..index+open_parenthesis+closing_parenthesis+1+repeated_size];
				decompressed_length += repetitions * get_length_compressed_v2(repeated);

				index += open_parenthesis + closing_parenthesis + 1 + repeated_size;
			},
			None => {
				decompressed_length += message.len() - index;
				index = message.len();
			}
		}
	}
	decompressed_length
}

fn part_2(compressed: &str) -> usize {
	get_length_compressed_v2(compressed)
}

fn main() -> aoc_utils::Result {
	let mut lines = aoc_utils::input::read_lines()?;
	let first_line = lines.next().expect("could not read first line")?;

	let decompressed_length = part_1(&first_line);
	println!("Decompressed length: {}", aoc_utils::output::highlight(decompressed_length));

	let decompressed_length_v2 = part_2(&first_line);
	println!("Decompressed length using version 2: {}", aoc_utils::output::highlight(decompressed_length_v2));
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{decompress,get_length_compressed_v2};

	#[test]
	fn test_decompress() {
		let test_data = vec![
			("ADVENT", "ADVENT"),
			("A(1x5)BC", "ABBBBBC"),
			("(3x3)XYZ", "XYZXYZXYZ"),
			("A(2x2)BCD(2x2)EFG", "ABCBCDEFEFG"),
			("(6x1)(1x3)A", "(1x3)A"),
			("X(8x2)(3x3)ABCY", "X(3x3)ABC(3x3)ABCY"),
		];
		for (compressed, expected) in test_data {
			assert_eq!(decompress(compressed), String::from(expected));
		}
	}

	#[test]
	fn test_get_length_compressed_v2() {
		let test_data = vec![
			("(3x3)XYZ", 9),
			("X(8x2)(3x3)ABCY", 20),
			("(27x12)(20x12)(13x14)(7x10)(1x12)A", 241920),
			("(25x3)(3x3)ABC(2x3)XY(5x2)PQRSTX(18x9)(3x2)TWO(5x7)SEVEN", 445),
		];
		for (compressed, expected_length) in test_data {
			assert_eq!(get_length_compressed_v2(compressed), expected_length);
		}
	}
}
