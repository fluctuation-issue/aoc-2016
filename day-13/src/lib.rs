pub struct MazeWallFinder {
	office_designer_favorite_number: u32,
}

impl MazeWallFinder {
	pub fn new(office_designer_favorite_number: u32) -> Self {
		Self { office_designer_favorite_number }
	}

	pub fn is_wall_at(&self, x: u32, y: u32) -> bool {
		let system = (x * x + 3 * x + 2 * x * y + y + y * y) + self.office_designer_favorite_number;
		bit_representation_count(system) % 2 == 1
	}
}

fn bit_representation_count(mut n: u32) -> u32 {
	let mut result = 0;
	while n > 0 {
		if (n & 1) == 1 {
			result += 1;
		}
		n >>= 1;
	}
	result
}

#[derive(Eq,PartialEq,Debug)]
pub struct Walk {
	pub cost: u32,
	pub position: Position,
	pub target: Position,
}

impl std::cmp::Ord for Walk {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.cost.cmp(&self.cost).then_with(|| {
			self.position
				.taxicab_distance_to(&self.target)
				.cmp(&other.position.taxicab_distance_to(&other.target))
		})
	}
}

impl std::cmp::PartialOrd for Walk {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

#[derive(Eq, PartialEq, Hash, Clone, Debug)]
pub struct Position {
	x: u32,
	y: u32,
}

impl Position {
	pub fn origin() -> Self {
		Self { x: 0, y: 0 }
	}

	pub fn new(x: u32, y: u32) -> Self {
		Self { x, y }
	}

	pub fn x(&self) -> u32 {
		self.x
	}

	pub fn y(&self) -> u32 {
		self.y
	}

	pub fn taxicab_distance_to(&self, other: &Self) -> u32 {
		((self.x as i32 - other.x as i32).abs() + (self.y as i32 - other.y as i32).abs()) as u32
	}
}

#[cfg(test)]
mod tests {
	use super::bit_representation_count;

	#[test]
	fn test_bit_representation_count() {
		assert_eq!(bit_representation_count(0), 0);
		assert_eq!(bit_representation_count(1), 1);
		assert_eq!(bit_representation_count(2), 1);
		assert_eq!(bit_representation_count(4), 1);
		assert_eq!(bit_representation_count(8), 1);
		assert_eq!(bit_representation_count(16), 1);
		assert_eq!(bit_representation_count(3), 2);
		assert_eq!(bit_representation_count(5), 2);
		assert_eq!(bit_representation_count(11), 3);
	}
}
