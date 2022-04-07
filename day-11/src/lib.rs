pub mod pick;

pub const FLOORS: usize = 4;

#[derive(Eq,PartialEq,Clone,Debug,Ord,PartialOrd)]
pub struct RadioactiveItem {
	pub kind: RadioactiveItemKind,
	pub name: String,
}

#[derive(Eq,PartialEq,Clone,Debug,Ord,PartialOrd)]
pub enum RadioactiveItemKind {
	Generator,
	Chip
}

#[derive(Eq,PartialEq,Clone,Debug)]
pub struct RadioactiveState {
	cost: usize,
	positions: [Vec<RadioactiveItem>; FLOORS],
	elevator_position: usize,
}

impl RadioactiveState {
	pub fn new(cost: usize, positions: [Vec<RadioactiveItem>; FLOORS], elevator_position: usize) -> Self {
		Self { cost, positions, elevator_position }
	}

	pub fn get_cost(&self) -> usize {
		self.cost
	}

	pub fn get_positions(&self) -> &[Vec<RadioactiveItem>; FLOORS] {
		&self.positions
	}

	pub fn get_elevator_position(&self) -> usize {
		self.elevator_position
	}

	pub fn all_items_have_been_moved(&self) -> bool {
		self.positions[..FLOORS-1].iter().all(|items| items.is_empty())
	}

	pub fn get_mean_position(&self) -> f32 {
		let counts = self.positions.iter().enumerate().fold((0, 0), |accumulated, current| {
			(accumulated.0 + current.1.len() * current.0, accumulated.1 + current.1.len())
		});
		counts.0 as f32 / counts.1 as f32
	}
}

impl std::cmp::Ord for RadioactiveState {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.cost.cmp(&self.cost)
			.then_with(|| if self.get_mean_position() < other.get_mean_position() {
				std::cmp::Ordering::Less
			} else if self.get_mean_position() > other.get_mean_position() {
				std::cmp::Ordering::Greater
			} else {
				std::cmp::Ordering::Equal
			})
	}
}

impl std::cmp::PartialOrd for RadioactiveState {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

#[derive(Debug)]
pub enum ParseRadioactiveStateError {
	FloorItemsUndefined,
	Io(std::io::Error),
	UnknownItemKind(String),
}

impl std::fmt::Display for ParseRadioactiveStateError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::FloorItemsUndefined => write!(f, "floor items could not be found"),
			Self::Io(io_error) => write!(f, "io error: {}", io_error),
			Self::UnknownItemKind(item_name) => write!(f, "item `{}` not known", item_name),
		}
	}
}

impl std::error::Error for ParseRadioactiveStateError {}

impl std::convert::TryFrom<aoc_utils::Lines> for RadioactiveState {
	type Error = ParseRadioactiveStateError;

	fn try_from(lines: aoc_utils::Lines) -> Result<Self, Self::Error> {
		let positions: [Vec<RadioactiveItem>; FLOORS] = Default::default();
		let mut result = RadioactiveState { cost: 0, positions, elevator_position: 0 };
		for (i, line) in lines.enumerate() {
			let line = line.map_err(Self::Error::Io)?;
			let line = line.replace("and", ",").replace(".", "");
			if i + 1 > result.positions.len() {
				break
			}
			let contains_position = match line.find("contains") {
				None => return Err(Self::Error::FloorItemsUndefined),
				Some(position) => position,
			};

			let components = line[contains_position+"contains".len()..].split(',')
				.map(|component| component.trim())
				.collect::<Vec<_>>();
			if components.len() == 1 && components[0] == "nothing relevant" {
				continue
			}
			for component in components {
				let item_string = String::from(component.replace("a ", "").replace("-compatible", "").trim());
				let mut item_components = item_string.split(' ');
				let name = item_components.next();
				let kind = item_components.next();

				if let Some((name, kind)) = name.zip(kind) {
					let item_kind = match kind {
						"microchip" => RadioactiveItemKind::Chip,
						"generator" => RadioactiveItemKind::Generator,
						item_kind => return Err(Self::Error::UnknownItemKind(item_kind.to_string())),
					};
					let item = RadioactiveItem { name: String::from(name), kind: item_kind };
					result.positions[i].push(item);
				}
			}
		}
		Ok(result)
	}
}

