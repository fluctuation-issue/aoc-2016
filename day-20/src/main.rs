use std::collections::HashSet;
use std::str::FromStr;

#[derive(Eq, PartialEq, Hash, Clone, Debug)]
struct Range {
	low: u32,
	high: u32,
}

#[derive(Debug)]
enum ParseRangeError {
	StringEmpty,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseRangeError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::StringEmpty => write!(f, "could not parse range from empty string"),
			Self::ParseInt(parse_int_error) => write!(f, "error parsing int: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseRangeError {}

impl std::str::FromStr for Range {
	type Err = ParseRangeError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let range_string = input.trim();
		if range_string.is_empty() {
			return Err(Self::Err::StringEmpty);
		}
		let mut components = range_string.split('-');
		let low = components
			.next()
			.expect("first")
			.parse::<u32>()
			.map_err(Self::Err::ParseInt)?;
		let high = components
			.next()
			.expect("second")
			.parse::<u32>()
			.map_err(Self::Err::ParseInt)?;
		Ok(Range { low, high })
	}
}

impl std::cmp::Ord for Range {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		self.low
			.cmp(&other.low)
			.then_with(|| self.len().cmp(&other.len()))
	}
}

impl std::cmp::PartialOrd for Range {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

impl std::fmt::Display for Range {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{} - {}", self.low, self.high)
	}
}

impl Range {
	fn is_in_range(&self, value: u32) -> bool {
		!(value < self.low || value > self.high)
	}

	fn len(&self) -> u32 {
		self.high - self.low + 1
	}

	fn collides_with(&self, other: &Self) -> bool {
		other.is_in_range(self.low) || self.is_in_range(other.low)
	}

	fn is_fully_included_in(&self, other: &Self) -> bool {
		self.low >= other.low && self.high <= other.high
	}
}

fn clear_included_ranges(ranges: Vec<Range>) -> Vec<Range> {
	let mut included = vec![false; ranges.len()];
	for (i, r) in ranges.iter().enumerate() {
		for (j, or) in ranges[i + 1..].iter().enumerate() {
			if r.is_fully_included_in(or) {
				included[i] = true;
			} else if or.is_fully_included_in(r) {
				included[i + j + 1] = true;
			}
		}
	}
	ranges
		.into_iter()
		.enumerate()
		.filter_map(|(index, range)| if !included[index] { Some(range) } else { None })
		.collect()
}

fn split_colliding_ranges(mut ranges: Vec<Range>) -> Vec<HashSet<Range>> {
	let mut result = Vec::<HashSet<Range>>::new();
	while !ranges.is_empty() {
		let first = ranges.remove(0);
		match result
			.iter()
			.position(|set| set.iter().any(|range| range.collides_with(&first)))
		{
			Some(index) => {
				result[index].insert(first);
			}
			None => {
				let mut new_set = HashSet::new();
				new_set.insert(first);
				result.push(new_set);
			}
		}
	}
	result
}

fn remove_collisions(ranges: Vec<Range>) -> Vec<Range> {
	let all_colliding_ranges = split_colliding_ranges(ranges);

	let mut result = Vec::new();
	for colliding_ranges in all_colliding_ranges {
		let mut colliding_ranges = colliding_ranges.into_iter().collect::<Vec<_>>();
		colliding_ranges.sort();
		if colliding_ranges.len() == 1 {
			result.extend(colliding_ranges);
			continue;
		}

		let (min, max) = colliding_ranges
			.iter()
			.fold((u32::MAX, u32::MIN), |acc, current| {
				(
					std::cmp::min(acc.0, current.low),
					std::cmp::max(acc.1, current.high),
				)
			});
		result.push(Range {
			low: min,
			high: max,
		});
	}

	result
}

fn merge_ranges(ranges: &mut Vec<Range>) {
	let mut i = 0;
	while i + 1 < ranges.len() {
		if ranges[i + 1].low == ranges[i].high + 1 {
			let removed = ranges.remove(i + 1);
			ranges[i].high = removed.high;
		} else {
			i += 1;
		}
	}
}

fn clean_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
	ranges.sort();
	eprintln!(
		"ranges before cleaning: {}",
		aoc_utils::output::highlight_soft(ranges.len())
	);
	let ranges = clear_included_ranges(ranges);
	eprintln!(
		"ranges after removing included: {}",
		aoc_utils::output::highlight_soft(ranges.len())
	);
	let mut ranges = remove_collisions(ranges);
	eprintln!(
		"ranges after removing collisions: {}",
		aoc_utils::output::highlight_soft(ranges.len())
	);
	merge_ranges(&mut ranges);
	eprintln!(
		"ranges after merging: {}",
		aoc_utils::output::highlight_soft(ranges.len())
	);
	ranges
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let ranges = lines
		.map(|line| Ok(Range::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<Range>>>()?;
	let ranges = clean_ranges(ranges);

	let first_available = ranges[0].high + 1;
	println!(
		"First available ip is : {}",
		aoc_utils::output::highlight(first_available)
	);

	let allowed_ips = 4294967295 - ranges.iter().fold(0, |acc, current| acc + current.len()) + 1;
	println!("Allowed ips: {}", aoc_utils::output::highlight(allowed_ips));
	Ok(())
}
