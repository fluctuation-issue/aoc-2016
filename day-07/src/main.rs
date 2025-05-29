use std::str::FromStr;

struct Ip7 {
	sequences: Vec<Ip7Sequence>
}

impl Ip7 {
	fn supports_tls(&self) -> bool {
		let any_regular_sequence_has_abba = self.sequences.iter().any(|sequence| match sequence {
			Ip7Sequence::Regular(sequence) => has_abba(sequence),
			Ip7Sequence::Hypernet(_) => false
		});
		let no_hypernet_sequence_has_abba = self.sequences.iter().all(|sequence| match sequence {
			Ip7Sequence::Regular(_) => true,
			Ip7Sequence::Hypernet(sequence) => !has_abba(sequence),
		});
		any_regular_sequence_has_abba && no_hypernet_sequence_has_abba
	}

	fn supports_ssl(&self) -> bool {
		let all_regular_aba = self.sequences.iter().flat_map(|sequence| match sequence {
			Ip7Sequence::Regular(sequence) => find_all_aba(sequence),
			Ip7Sequence::Hypernet(_) => vec![],
		}).collect::<Vec<_>>();
		let all_hypernet_aba = self.sequences.iter().flat_map(|sequence| match sequence {
			Ip7Sequence::Regular(_) => vec![],
			Ip7Sequence::Hypernet(sequence) => find_all_aba(sequence),
		}).collect::<Vec<_>>();
		all_regular_aba.iter().any(|(_, out_character, in_character)|
			all_hypernet_aba
				.iter().any(|(_, hypernet_out_character, hypernet_in_character)| out_character == hypernet_in_character && in_character == hypernet_out_character)
		)
	}
}

fn has_abba(string: &str) -> bool {
	if string.len() < 4 {
		return false
	}
	let characters = string.chars().collect::<Vec<char>>();
	for i in 0..characters.len()-3 {
		if characters[i] != characters[i+1] && characters[i] == characters[i+3] && characters[i+1] == characters[i+2] {
			return true
		}
	}
	false
}

fn find_all_aba(string: &str) -> Vec<(usize, char, char)> {
	if string.len() < 3 {
		return vec![]
	}
	let mut result = Vec::new();
	let characters = string.chars().collect::<Vec<char>>();
	for i in 0..characters.len()-2 {
		if characters[i] == characters[i+2] && characters[i] != characters[i+1] {
			result.push((i, characters[i], characters[i+1]));
		}
	}
	result
}

#[derive(Debug,Eq,PartialEq)]
enum Ip7Sequence {
	Regular(String),
	Hypernet(String),
}

#[derive(Debug)]
enum ParseIp7Error {
	HypernetSequenceIncomplete,
}

impl std::fmt::Display for ParseIp7Error {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::HypernetSequenceIncomplete => write!(f, "the hypernet sequence is incomplete"),
		}
	}
}

impl std::error::Error for ParseIp7Error {}

impl std::str::FromStr for Ip7 {
	type Err = ParseIp7Error;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut current_position = 0;
		let mut sequences = Vec::new();
		let open_bracket_positions = string.match_indices('[');
		for (open_bracket_position, _) in open_bracket_positions {
			let regular_sequence = &string[current_position..open_bracket_position];
			if !regular_sequence.is_empty() {
				sequences.push(Ip7Sequence::Regular(String::from(regular_sequence)));
			}
			let close_bracket_position = match string[open_bracket_position..].find(']') {
				Some(position) => open_bracket_position + position,
				None => return Err(Self::Err::HypernetSequenceIncomplete)
			};
			let hypernet_sequence = &string[open_bracket_position+1..close_bracket_position];
			if !hypernet_sequence.is_empty() {
				sequences.push(Ip7Sequence::Hypernet(String::from(hypernet_sequence)));
			}

			current_position = close_bracket_position + 1;
		}
		if !&string[current_position..].is_empty() {
			sequences.push(Ip7Sequence::Regular(String::from(&string[current_position..])));
		}
		Ok(Self { sequences })
	}
}

fn part_1(ips: &[Ip7]) -> usize {
	ips.iter().filter(|ip| ip.supports_tls()).count()
}

fn part_2(ips: &[Ip7]) -> usize {
	ips.iter().filter(|ip| ip.supports_ssl()).count()
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let ips = lines.map(|line| Ok(Ip7::from_str(&line?)?)).collect::<aoc_utils::Result<Vec<Ip7>>>()?;
	let ips_supporting_tls = part_1(&ips);
	println!("{} ips support transport layer snooping", aoc_utils::output::highlight(ips_supporting_tls));

	let ips_supporting_ssl = part_2(&ips);
	println!("{} ips support super secret listening", aoc_utils::output::highlight(ips_supporting_ssl));
	Ok(())
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;
	use super::{Ip7,Ip7Sequence};

	#[test]
	fn parse_ip7() {
		let ip = Ip7::from_str("abba[mnop]qrst").expect("error parsing ip7");
		assert_eq!(ip.sequences, vec![
			Ip7Sequence::Regular(String::from("abba")),
			Ip7Sequence::Hypernet(String::from("mnop")),
			Ip7Sequence::Regular(String::from("qrst")),
		]);
	}

	#[test]
	fn supports_tls() {
		let ips = vec!["abba[mnop]qrst", "ioxxoj[asdfgh]zxcvbn"].into_iter().map(|string| Ip7::from_str(string).unwrap());
		for ip in ips {
			assert!(ip.supports_tls());
		}
	}

	#[test]
	fn does_not_supports_tls() {
		let ips = vec!["abcd[bddb]xyyx", "aaaa[qwer]tyui"].into_iter().map(|string| Ip7::from_str(string).unwrap());
		for ip in ips {
			assert!(!ip.supports_tls());
		}
	}

	#[test]
	fn supports_ssl() {
		let ips = vec!["aba[bab]xyz", "aaa[kek]eke", "zazbz[bzb]cdb"].into_iter().map(|string| Ip7::from_str(string).unwrap());
		for ip in ips {
			assert!(ip.supports_ssl());
		}
	}

	#[test]
	fn does_not_supports_ssl() {
		let ips = vec!["xyx[xyx]xyx"].into_iter().map(|string| Ip7::from_str(string).unwrap());
		for ip in ips {
			assert!(!ip.supports_ssl());
		}
	}
}

