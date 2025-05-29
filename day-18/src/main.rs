fn tiles_string_to_is_safe(string: &str) -> Vec<bool> {
	string
		.chars()
		.map(|character| character == '.')
		.collect::<Vec<bool>>()
}

fn is_safe_to_tile_string(is_safe_row: &[bool]) -> String {
	is_safe_row
		.iter()
		.map(|is_safe| if *is_safe { '.' } else { '^' })
		.collect()
}

fn new_tile_is_trap(
	previous_left_is_trap: bool,
	previous_center_is_trap: bool,
	previous_right_is_trap: bool,
) -> bool {
	struct NewTileIsTrapConditions {
		previous_left: bool,
		previous_center: bool,
		previous_right: bool,
	}

	impl NewTileIsTrapConditions {
		fn new(left: bool, center: bool, right: bool) -> Self {
			Self {
				previous_left: left,
				previous_center: center,
				previous_right: right,
			}
		}

		fn new_tile_should_be_trap(&self) -> bool {
			self.condition_1() || self.condition_2() || self.condition_3() || self.condition_4()
		}

		fn condition_1(&self) -> bool {
			self.previous_left && self.previous_center && !self.previous_right
		}
		fn condition_2(&self) -> bool {
			self.previous_center && self.previous_right && !self.previous_left
		}
		fn condition_3(&self) -> bool {
			self.previous_left && !self.previous_center && !self.previous_right
		}
		fn condition_4(&self) -> bool {
			self.previous_right && !self.previous_left && !self.previous_center
		}
	}

	NewTileIsTrapConditions::new(
		previous_left_is_trap,
		previous_center_is_trap,
		previous_right_is_trap,
	)
	.new_tile_should_be_trap()
}

fn generate_new_tiles(is_safe_row: &[bool]) -> Vec<bool> {
	let mut result = Vec::new();
	for i in 0..is_safe_row.len() {
		let previous_left_is_safe = if i < 1 { true } else { is_safe_row[i - 1] };
		let previous_right_is_safe = if i > is_safe_row.len() - 2 {
			true
		} else {
			is_safe_row[i + 1]
		};
		let previous_center_is_safe = is_safe_row[i];
		result.push(!new_tile_is_trap(
			!previous_left_is_safe,
			!previous_center_is_safe,
			!previous_right_is_safe,
		));
	}
	result
}

fn generate_map(start_row: &str, rows: usize) -> String {
	let mut current_tiles = tiles_string_to_is_safe(start_row);
	let mut result = String::from(start_row);
	for _ in 0..rows {
		current_tiles = generate_new_tiles(&current_tiles);
		result += "\n";
		result += &is_safe_to_tile_string(&current_tiles);
	}
	result
}

fn main() -> aoc_utils::Result {
	let mut lines = aoc_utils::input::read_lines()?;
	let input = lines.next().expect("could not read first line")?;

	let map = generate_map(&input, 39);
	let safe_tiles = map.chars().fold(0, |acc, character| {
		acc + if character == '.' { 1 } else { 0 }
	});
	println!("Safe tiles: {}", aoc_utils::output::highlight(safe_tiles));

	let map = generate_map(&input, 399_999);
	let safe_tiles = map.chars().fold(0, |acc, character| {
		acc + if character == '.' { 1 } else { 0 }
	});
	println!("Safe tiles: {}", aoc_utils::output::highlight(safe_tiles));
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{
		generate_map, generate_new_tiles, is_safe_to_tile_string, tiles_string_to_is_safe,
	};

	#[test]
	fn test_generate_new_tiles() {
		let rows = vec!["..^^.", ".^^^^", "^^..^"];
		for i in 0..rows.len() - 1 {
			let previous_row = rows[i];
			let row = rows[i + 1];
			assert_eq!(
				is_safe_to_tile_string(&generate_new_tiles(&tiles_string_to_is_safe(previous_row))),
				row.to_string()
			);
		}
	}

	#[test]
	fn test_generate_maps() {
		assert_eq!(
			generate_map("..^^.", 2),
			r#"..^^.
.^^^^
^^..^"#
		);

		assert_eq!(
			generate_map(".^^.^.^^^^", 9),
			r#".^^.^.^^^^
^^^...^..^
^.^^.^.^^.
..^^...^^^
.^^^^.^^.^
^^..^.^^..
^^^^..^^^.
^..^^^^.^^
.^^^..^.^^
^^.^^^..^^"#
		);
	}
}
