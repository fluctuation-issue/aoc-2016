pub struct Resolution {
	width: usize,
	height: usize,
}

impl Resolution {
	pub fn get_width(&self) -> usize {
		self.width
	}

	pub fn get_height(&self) -> usize {
		self.height
	}
}

pub struct Screen {
	resolution: Resolution,
	pixels: Vec<bool>,
}

impl Screen {
	pub fn new() -> Self {
		Self::new_with_resolution(Resolution { width: 50, height: 6 })
	}

	pub fn new_with_resolution(resolution: Resolution) -> Self {
		let pixels = vec![false; resolution.width * resolution.height];
		Self { resolution, pixels }
	}

	pub fn get_resolution(&self) -> &Resolution {
		&self.resolution
	}

	pub fn set_pixel(&mut self, x: usize, y: usize, state: bool) {
		self.pixels[x + y * self.resolution.width] = state;
	}

	pub fn get_pixel(&self, x: usize, y: usize) -> bool {
		self.pixels[x + y * self.resolution.width]
	}

	pub fn get_pixels(&self) -> &Vec<bool> {
		&self.pixels
	}
}

impl Default for Screen {
	fn default() -> Self {
		Self::new()
	}
}

#[derive(Eq,PartialEq,Debug)]
pub enum DrawInstruction {
	OriginRect { width: usize, height: usize },
	RotateRow { row: usize, x_shift: usize },
	RotateColumn { column: usize, y_shift: usize }
}

#[derive(Debug,Eq,PartialEq)]
pub enum ParseDrawInstructionError {
	EmptyString,
	UnknownInstruction,
	MissingRectangleSize,
	MissingRectangleWidth,
	MissingRectangleHeight,
	MissingRow,
	MissingShiftX,
	MissingColumn,
	MissingShiftY,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseDrawInstructionError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::EmptyString => write!(f, "could not parse draw instruction from empty string"),
			Self::MissingRectangleSize => write!(f, "rectangle size is missing"),
			Self::MissingRectangleWidth => write!(f, "rectangle width is missing"),
			Self::MissingRectangleHeight => write!(f, "rectangle height is missing"),
			Self::MissingRow => write!(f, "row is missing"),
			Self::MissingShiftX => write!(f, "shift x is missing"),
			Self::MissingColumn => write!(f, "column is missing"),
			Self::MissingShiftY => write!(f, "shift y is missing"),
			Self::UnknownInstruction => write!(f, "unknown draw instruction"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseDrawInstructionError {}

impl std::str::FromStr for DrawInstruction {
	type Err = ParseDrawInstructionError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		if string.is_empty() {
			return Err(Self::Err::EmptyString)
		}
		if string.starts_with("rect") {
			parse_draw_instruction_origin_rectangle(string)
		} else if string.starts_with("rotate row") {
			parse_draw_instruction_rotate_row(string)
		} else if string.starts_with("rotate colum") {
			parse_draw_instruction_rotate_column(string)
		} else {
			Err(Self::Err::UnknownInstruction)
		}
	}
}

fn parse_draw_instruction_origin_rectangle(string: &str) -> Result<DrawInstruction,ParseDrawInstructionError> {
	let rectangle_size_string = match string.split_whitespace().nth(1) {
		Some(size_string) => size_string,
		None => return Err(ParseDrawInstructionError::MissingRectangleSize)
	};
	let components = rectangle_size_string
		.split('x')
		.filter(|component| !component.is_empty())
		.map(|size| size.parse::<usize>())
		.collect::<Result<Vec<usize>,_>>()
		.map_err(ParseDrawInstructionError::ParseInt)?;
	if components.is_empty() {
		Err(ParseDrawInstructionError::MissingRectangleWidth)
	} else if components.len() < 2 {
		Err(ParseDrawInstructionError::MissingRectangleHeight)
	} else {
		Ok(DrawInstruction::OriginRect { width: components[0], height: components[1] })
	}
}

fn parse_draw_instruction_rotate_row(string: &str) -> Result<DrawInstruction,ParseDrawInstructionError> {
	let y_location = match string.find("y=") {
		Some(position) => position,
		None => return Err(ParseDrawInstructionError::MissingRow),
	};
	let components = &string[y_location+"y=".len()..]
		.split("by")
		.filter_map(|component| {
			let result = component.trim();
			if result.is_empty() { None } else { Some(result) }
		})
		.map(|size| size.trim().parse::<usize>())
		.collect::<Result<Vec<usize>,_>>()
		.map_err(ParseDrawInstructionError::ParseInt)?;
	if components.is_empty() {
		Err(ParseDrawInstructionError::MissingRow)
	} else if components.len() < 2 {
		Err(ParseDrawInstructionError::MissingShiftX)
	} else {
		Ok(DrawInstruction::RotateRow { row: components[0], x_shift: components[1] })
	}
}

fn parse_draw_instruction_rotate_column(string: &str) -> Result<DrawInstruction,ParseDrawInstructionError> {
	let y_location = match string.find("x=") {
		Some(position) => position,
		None => return Err(ParseDrawInstructionError::MissingColumn),
	};
	let components = &string[y_location+"x=".len()..]
		.split("by")
		.filter_map(|component| {
			let result = component.trim();
			if result.is_empty() { None } else { Some(result) }
		})
		.map(|size| size.parse::<usize>())
		.collect::<Result<Vec<usize>,_>>()
		.map_err(ParseDrawInstructionError::ParseInt)?;
	if components.is_empty() {
		Err(ParseDrawInstructionError::MissingColumn)
	} else if components.len() < 2 {
		Err(ParseDrawInstructionError::MissingShiftY)
	} else {
		Ok(DrawInstruction::RotateColumn { column: components[0], y_shift: components[1] })
	}
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;
	use super::{ParseDrawInstructionError,DrawInstruction};

	#[test]
	fn parse_draw_instruction_unknown() {
		assert_eq!(DrawInstruction::from_str("test"), Err(ParseDrawInstructionError::UnknownInstruction));
	}

	#[test]
	fn parse_draw_instruction_missing_size() {
		assert_eq!(DrawInstruction::from_str("rect"), Err(ParseDrawInstructionError::MissingRectangleSize));
	}

	#[test]
	fn parse_draw_instruction_missing_width() {
		assert_eq!(DrawInstruction::from_str("rect x"), Err(ParseDrawInstructionError::MissingRectangleWidth));
	}

	#[test]
	fn parse_draw_instruction_missing_height() {
		assert_eq!(DrawInstruction::from_str("rect 12x"), Err(ParseDrawInstructionError::MissingRectangleHeight));
	}

	#[test]
	fn parse_draw_instruction_missing_row() {
		assert_eq!(DrawInstruction::from_str("rotate row"), Err(ParseDrawInstructionError::MissingRow));
		assert_eq!(DrawInstruction::from_str("rotate row y="), Err(ParseDrawInstructionError::MissingRow));
		assert_eq!(DrawInstruction::from_str("rotate row y= by"), Err(ParseDrawInstructionError::MissingRow));
	}

	#[test]
	fn parse_draw_instruction_missing_shift_x() {
		assert_eq!(DrawInstruction::from_str("rotate row y=12 by"), Err(ParseDrawInstructionError::MissingShiftX));
	}

	#[test]
	fn parse_draw_instruction_missing_column() {
		assert_eq!(DrawInstruction::from_str("rotate column"), Err(ParseDrawInstructionError::MissingColumn));
		assert_eq!(DrawInstruction::from_str("rotate column x="), Err(ParseDrawInstructionError::MissingColumn));
		assert_eq!(DrawInstruction::from_str("rotate column x= by"), Err(ParseDrawInstructionError::MissingColumn));
	}

	#[test]
	fn parse_draw_instruction_missing_shift_y() {
		assert_eq!(DrawInstruction::from_str("rotate column x=12 by"), Err(ParseDrawInstructionError::MissingShiftY));
	}

	#[test]
	fn parse_rotate_origin_rectangle() {
		assert_eq!(DrawInstruction::from_str("rect 2x50"), Ok(DrawInstruction::OriginRect { width: 2, height: 50 }));
	}

	#[test]
	fn parse_rotate_row() {
		assert_eq!(DrawInstruction::from_str("rotate row y=12 by 2"), Ok(DrawInstruction::RotateRow { row: 12, x_shift: 2 }));
	}

	#[test]
	fn parse_rotate_column() {
		assert_eq!(DrawInstruction::from_str("rotate column x=12 by 2"), Ok(DrawInstruction::RotateColumn { column: 12, y_shift: 2 }));
	}
}
