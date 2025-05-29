use std::str::FromStr;

#[derive(Clone)]
struct Disc {
	positions_count: u32,
	position_at_zero: u32,
}

#[derive(Eq, PartialEq, Debug)]
enum ParseDiscError {
	PositionsCountMissing,
	PositionAtZeroMissing,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseDiscError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::PositionsCountMissing => write!(f, "could not find the number of positions"),
			Self::PositionAtZeroMissing => write!(f, "could not find the position at time 0"),
			Self::ParseInt(parse_int_error) => {
				write!(f, "error parsing integer: {}", parse_int_error)
			}
		}
	}
}

impl std::error::Error for ParseDiscError {}

impl std::str::FromStr for Disc {
	type Err = ParseDiscError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let positions_count = match string.find("has").zip(string.find("positions;")) {
			Some((has_index, positions_index)) => string[has_index + "has".len()..positions_index]
				.trim()
				.parse::<u32>()
				.map_err(Self::Err::ParseInt),
			None => return Err(Self::Err::PositionsCountMissing),
		}?;
		let position_at_zero = match string.find("at position").zip(string.find('.')) {
			Some((at_position_index, dot_index)) => string
				[at_position_index + "at position".len()..dot_index]
				.trim()
				.parse::<u32>()
				.map_err(Self::Err::ParseInt),
			None => return Err(Self::Err::PositionAtZeroMissing),
		}?;
		Ok(Self {
			positions_count,
			position_at_zero,
		})
	}
}

fn can_get_capsule_at_time(time: u32, discs: &[Disc]) -> bool {
	discs.iter().enumerate().all(|(index, disc)| {
		(disc.position_at_zero + time + index as u32 + 1) % disc.positions_count == 0
	})
}

fn find_first_time_capsule_can_be_obtained(discs: &[Disc]) -> u32 {
	let mut time = 0;
	let mut can_get_capsule = false;
	while !can_get_capsule {
		time += 1;
		can_get_capsule = can_get_capsule_at_time(time, discs);
	}
	time
}

fn part_1(discs: &[Disc]) -> u32 {
	find_first_time_capsule_can_be_obtained(discs)
}

fn part_2(discs: &[Disc]) -> u32 {
	let mut discs: Vec<Disc> = discs.iter().map(Clone::clone).collect();
	discs.push(Disc {
		positions_count: 11,
		position_at_zero: 0,
	});
	let discs = discs;
	find_first_time_capsule_can_be_obtained(&discs)
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let discs = lines
		.into_iter()
		.map(|line| Ok(Disc::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<Disc>>>()?;

	let time = part_1(&discs);
	println!("First time capsule could be gotten: {}", aoc_utils::output::highlight(time));

	let time = part_2(&discs);
	println!(
		"First time capsule could be gotten with additional disc: {}",
		aoc_utils::output::highlight(time)
	);
	Ok(())
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;

	use super::{part_1, Disc};

	#[test]
	fn test_example_part_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let discs = lines
					.into_iter()
					.map(|line| Ok(Disc::from_str(&line?)?))
					.collect::<aoc_utils::Result<Vec<Disc>>>()?;
				Ok(part_1(&discs))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			5,
		)
		.expect("could not parse example");
	}
}
