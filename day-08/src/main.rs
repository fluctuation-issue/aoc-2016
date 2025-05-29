use std::str::FromStr;

use day_08::{Screen,DrawInstruction};

fn follow_draw_instructions(instructions: &[DrawInstruction]) -> Screen {
	let mut screen = Screen::new();
	for instruction in instructions {
		match instruction {
			DrawInstruction::OriginRect { width, height } => {
				for y in 0..*height {
					for x in 0..*width {
						screen.set_pixel(x, y, true);
					}
				}
			},
			DrawInstruction::RotateRow { row, x_shift } => {
				let width = screen.get_resolution().get_width();
				let mut current_row = vec![false; width];
				for (x, current_pixel) in current_row.iter_mut().enumerate() {
					*current_pixel = screen.get_pixel(x, *row);
				}
				for (x, pixel) in current_row.iter().enumerate() {
					screen.set_pixel((x + x_shift) % width, *row, *pixel);
				}
			},
			DrawInstruction::RotateColumn { column, y_shift } => {
				let height = screen.get_resolution().get_height();
				let mut current_column = vec![false; height];
				for (y, current_pixel) in current_column.iter_mut().enumerate() {
					*current_pixel = screen.get_pixel(*column, y);
				}
				for (y, pixel) in current_column.iter().enumerate() {
					screen.set_pixel(*column, (y + y_shift) % height, *pixel);
				}
			}
		}
	}
	screen
}

fn count_lit_pixels(screen: &Screen) -> usize {
	let mut result = 0;
	for y in 0..screen.get_resolution().get_height() {
		for x in 0..screen.get_resolution().get_width() {
			if screen.get_pixel(x, y) {
				result += 1;
			}
		}
	}
	result
}

fn part_1(instructions: &[DrawInstruction]) -> usize {
	let screen = follow_draw_instructions(instructions);
	count_lit_pixels(&screen)
}

fn part_2(instructions: &[DrawInstruction]) {
	let screen = follow_draw_instructions(instructions);
	for y in 0..screen.get_resolution().get_height() {
		for x in 0..screen.get_resolution().get_width() {
			print!("{}", if screen.get_pixel(x, y) { '#' } else { ' ' });
		}
		println!()
	}
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let draw_instructions = lines
		.map(|line| Ok(DrawInstruction::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<DrawInstruction>>>()?;
	let lit_pixels = part_1(&draw_instructions);
	println!("{} pixels should be lit.", aoc_utils::output::highlight(lit_pixels));

	part_2(&draw_instructions);
	Ok(())
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;

	use super::part_1;
	use day_08::DrawInstruction;
	#[test]
	fn test_part_1() {
		/*
		rect 3x2 creates a small rectangle in the top-left corner:

		###....
		###....
		.......

		rotate column x=1 by 1 rotates the second column down by one pixel:

		#.#....
		###....
		.#.....

		rotate row y=0 by 4 rotates the top row right by four pixels:

		....#.#
		###....
		.#.....
		rotate column x=1 by 1
	*/
		let instructions = vec!["rect 3x2", "rotate column x=1 by 1", "rotate row y=0 by 4", "rotate column x=1 by 1"]
			.into_iter()
			.map(|string| DrawInstruction::from_str(string).unwrap())
			.collect::<Vec<DrawInstruction>>();
		assert_eq!(part_1(&instructions), 6);
	}
}
