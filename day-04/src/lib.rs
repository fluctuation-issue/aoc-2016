use std::collections::HashMap;

pub struct Room {
	number: String,
	sector_id: u32,
	checksum: String
}

impl Room {
	pub fn sector_id(&self) -> u32 {
		self.sector_id
	}
}

impl std::fmt::Display for Room {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}-{}[{}]", self.number, self.sector_id, self.checksum)
	}
}

#[derive(Debug)]
pub enum ParseRoomError {
	EmptyString,
	SectorIdMissing,
	ParseInt(std::num::ParseIntError),
	ChecksumMissing,
	ChecksumEmpty,
}

impl std::fmt::Display for ParseRoomError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::EmptyString => write!(f, "string is empty"),
			Self::SectorIdMissing => write!(f, "no sector ids were provided"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
			Self::ChecksumMissing => write!(f, "checksum is missing"),
			Self::ChecksumEmpty => write!(f, "checksum is empty"),
		}
	}
}

impl std::error::Error for ParseRoomError {}

impl std::str::FromStr for Room {
	type Err = ParseRoomError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		if string.is_empty() {
			return Err(Self::Err::EmptyString)
		}
		let (open_bracket, close_bracket) = match string.find('[').zip(string.find(']')) {
			Some(brackets) => brackets,
			None => return Err(Self::Err::ChecksumMissing),
		};
		let checksum = String::from(&string[open_bracket+1..close_bracket]);
		if checksum.is_empty() {
			return Err(Self::Err::ChecksumEmpty)
		}
		let string = &string[..open_bracket];
		let last_dash = match string.rfind('-') {
			None => return Err(Self::Err::SectorIdMissing),
			Some(dash) => dash,
		};
		let number = String::from(&string[..last_dash]);
		let sector_id = string[last_dash+1..].parse::<u32>().map_err(Self::Err::ParseInt)?;
		Ok(Self { number, sector_id, checksum })
	}
}

pub fn is_room_valid(room: &Room) -> bool {
	let mut letter_occurences = HashMap::new();
	for letter in room.number.chars() {
		match letter_occurences.get_mut(&letter) {
			Some(occurences) => *occurences += 1,
			None => { letter_occurences.insert(letter, 1); },
		}
	}
	let letter_occurences = letter_occurences;
	let mut previous = Option::<(char, usize)>::None;
	for letter in room.checksum.chars() {
		let current_letter_occurences = match letter_occurences.get(&letter) {
			None => return false,
			Some(occurences) => occurences,
		};
		if let Some((previous_letter, previous_occurences)) = previous {
			match previous_occurences.cmp(current_letter_occurences) {
				std::cmp::Ordering::Less => return false,
				std::cmp::Ordering::Equal => if letter < previous_letter { return false },
				std::cmp::Ordering::Greater => ()
			}
		}
		previous = Some((letter, *current_letter_occurences));
	}
	true
}

pub fn decrypt_name(room: &Room) -> String {
	let rotate_offset = (room.sector_id % 26) as u8;
	room.number.split('-').map(|component| {
		component.chars().map(|character| {
			let rotated_byte = (((character as u8) - b'a' + rotate_offset) % 26) + b'a';
			rotated_byte as char
		}).collect::<String>()
	}).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;
	use super::{Room,is_room_valid,decrypt_name};

	#[test]
	fn valid_rooms() {
		let rooms = vec![
			"aaaaa-bbb-z-y-x-123[abxyz]",
			"a-b-c-d-e-f-g-h-987[abcde]",
			"not-a-real-room-404[oarel]"
		].into_iter().map(|room_string| Room::from_str(room_string).unwrap());
		for room in rooms {
			assert!(is_room_valid(&room));
		}
	}

	#[test]
	fn invalid_rooms() {
		let rooms = vec!["totally-real-room-200[decoy]"].into_iter().map(|room_string| Room::from_str(room_string).unwrap());
		for room in rooms {
			assert!(!is_room_valid(&room));
		}
	}

	#[test]
	fn test_decrypt_name() {
		let room = Room::from_str("qzmt-zixmtkozy-ivhz-343[m]").unwrap();
		assert_eq!(decrypt_name(&room), "very encrypted name");
	}
}
