use md5::{md5,md5_digest_to_hex};

fn find_password(prefix: &str, desired_digest_prefix: &str) -> String {
	let mut suffix = 0;
	let mut password = String::new();
	while password.len() < 8 {

		let to_hash = format!("{}{}", prefix, suffix);
		let digest = md5_digest_to_hex(md5(&to_hash));
		if digest.starts_with(desired_digest_prefix) {
			password.push(digest.chars().nth(5).unwrap());
			eprintln!("suffix: {} / password: {}", suffix, password);
		}
		suffix += 1;
	}
	password
}

fn find_password_v2(prefix: &str, desired_digest_prefix: &str) -> String {
	print!("\x1b[2J"); // clear screen
	let mut matchings = Vec::new();

	let mut suffix = 0;
	let mut password_letters = [None; 8];
	while password_letters.iter().any(|letter| letter.is_none()) {
		let to_hash = format!("{}{}", prefix, suffix);
		suffix += 1;

		let digest = md5_digest_to_hex(md5(&to_hash));
		if digest.starts_with(desired_digest_prefix) {
			matchings.push((suffix - 1, digest.clone()));

			let placement = match digest.chars().nth(5).unwrap().to_digit(10) {
				Some(index) if index < 8 => index as usize,
				None => continue,
				_ => continue,
			};
			let letter = digest.chars().nth(6).unwrap();
			if password_letters[placement].is_none() {
				password_letters[placement] = Some(letter);
			}
		}

		let password = password_letters.iter().map(|letter| letter.unwrap_or('*')).collect::<String>();
		eprint!("\x1b[1;1H"); // move to previous line
		eprintln!("Suffix: {} / password {} / digest {}", suffix - 1, password, digest);

		for (suffix, matching) in &matchings {
			eprintln!("{} {}", suffix, matching);
		}
	}
	password_letters.iter().map(|letter| letter.unwrap()).collect::<String>()
}


fn part_1(prefix: &str) -> String {
	find_password(prefix, "00000")
 }

fn part_2(prefix: &str) -> String {
	find_password_v2(prefix, "00000")
}

fn main() -> aoc_utils::Result {
	let mut lines = aoc_utils::input::read_lines()?;
	let prefix = lines.next().expect("need a single line")?;

	let timer = std::time::Instant::now();
	let door_password = part_1(&prefix);
	println!("The door password is: {}", aoc_utils::output::highlight(door_password));
	eprintln!("elapsed time: {}", timer.elapsed().as_secs_f32());

	let timer = std::time::Instant::now();
	let door_password = part_2(&prefix);
	println!("The updated door password is: {}", aoc_utils::output::highlight(door_password));
	eprintln!("elapsed time: {}", timer.elapsed().as_secs_f32());
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::find_password_v2;

	#[test] #[ignore]
	fn test_find_password_v2_with_real_world_example() {
		assert_eq!(find_password_v2("ugkcyxxp", "00000"), "f2c730e5");
	}
}
