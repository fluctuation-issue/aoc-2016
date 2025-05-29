use std::str::FromStr;

use day_04::{decrypt_name, is_room_valid, Room};

fn part_1(rooms: &[Room]) -> u32 {
	rooms
		.iter()
		.filter_map(|room| {
			if is_room_valid(room) {
				Some(room.sector_id())
			} else {
				None
			}
		})
		.sum::<u32>()
}

fn part_2(rooms: &[Room]) {
	for room in rooms {
		eprintln!(
			"{} decrypted name is {}",
			room,
			aoc_utils::output::highlight_soft(decrypt_name(room))
		);
	}
	if let Some(storage_room) = rooms.iter().find(|room| {
		let decrypted_name = decrypt_name(room);
		decrypted_name.contains("storage") && decrypted_name.contains("north")
	}) {
		println!(
			"Room {} with decrypted name {} contains North Pole objects. Its sector ID is {}.",
			aoc_utils::output::highlight_soft(storage_room),
			aoc_utils::output::highlight_soft(decrypt_name(storage_room)),
			aoc_utils::output::highlight(storage_room.sector_id()),
		);
	}
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let rooms = lines
		.map(|line| Ok(Room::from_str(&line?)?))
		.collect::<aoc_utils::Result<Vec<Room>>>()?;
	let sector_ids_sum = part_1(&rooms);
	println!(
		"The sum of sector ids of valid rooms is: {}.",
		aoc_utils::output::highlight(sector_ids_sum)
	);

	part_2(&rooms);

	Ok(())
}
