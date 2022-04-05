use std::str::FromStr;

use day_04::{Room,is_room_valid,decrypt_name};

fn part_1(rooms: &[Room]) -> u32 {
	rooms
		.iter()
		.filter_map(|room| if is_room_valid(room) { Some(room.sector_id()) } else { None })
		.sum::<u32>()
}

fn part_2(rooms: &[Room]) {
	for room in rooms {
		println!("{} decrypted name is {}", room, decrypt_name(room));
	}
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let rooms = lines.map(|line| Ok(Room::from_str(&line?)?)).collect::<Result<Vec<Room>,Box<dyn std::error::Error>>>()?;
	let sector_ids_sum = part_1(&rooms);
	println!("The sum of sector ids of valid rooms is: {}.", sector_ids_sum);

	part_2(&rooms);
	Ok(())
}

