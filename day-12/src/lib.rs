use std::collections::HashMap;

#[derive(Debug,Eq,PartialEq,Clone)]
pub enum Instruction {
	Copy { value: Value, destination: Register },
	Increment { destination: Register },
	Decrement { destination: Register },
	JumpNotZero { value: Value, offset: i32 },
}

#[derive(Debug,Eq,PartialEq,Clone)]
pub enum Value {
	Constant(i32),
	Register(Register),
}

#[derive(Debug,Eq,PartialEq,Clone)]
pub struct Register(pub char);

#[derive(Debug,Eq,PartialEq)]
pub enum ParseInstructionError {
	EmptyString,
	UnknownInstruction,
	ValueMissing,
	RegisterMissing,
	OffsetMissing,
	ParseInt(std::num::ParseIntError),
	ParseRegister(ParseRegisterError),
}

impl std::fmt::Display for ParseInstructionError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::EmptyString => write!(f, "the string to parse is empty"),
			Self::UnknownInstruction => write!(f, "the instruction is not known"),
			Self::ValueMissing => write!(f, "value is missing"),
			Self::RegisterMissing => write!(f, "register is missing"),
			Self::OffsetMissing => write!(f, "offset is missing"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
			Self::ParseRegister(parse_register_error) => {
				match parse_register_error {
					ParseRegisterError::TooLong => write!(f, "register name is too long"),
					ParseRegisterError::NotAsciiAlphabetic => write!(f, "register name must be ascii alphabetic"),
					ParseRegisterError::OutOfRange => write!(f, "register name is out of range"),
				}
			}
		}
	}
}

impl std::error::Error for ParseInstructionError {}

#[derive(Debug,Eq,PartialEq)]
pub enum ParseRegisterError {
	TooLong,
	NotAsciiAlphabetic,
	OutOfRange,
}

impl std::str::FromStr for Instruction {
	type Err = ParseInstructionError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		if string.is_empty() {
			return Err(Self::Err::EmptyString)
		}
		if let Some(copy_string) = string.strip_prefix("cpy") {
			let mut components = copy_string.trim().split(' ').filter(|component| !component.is_empty());
			let value = match components.next() {
				Some(value) => value,
				None => return Err(Self::Err::ValueMissing),
			};
			let value = parse_value(value)?;
			let register = match components.next() {
				Some(register) => register,
				None => return Err(Self::Err::RegisterMissing),
			};
			let register = parse_register(register)?;
			Ok(Instruction::Copy { value, destination: register })
		} else if let Some(decrement_string) = string.strip_prefix("dec") {
			let decrement_string = decrement_string.trim();
			let destination = parse_register(decrement_string)?;
			Ok(Instruction::Decrement { destination })
		} else if let Some(increment_string) = string.strip_prefix("inc") {
			let increment_string = increment_string.trim();
			let destination = parse_register(increment_string)?;
			Ok(Instruction::Increment { destination })
		} else if let Some(jump_not_zero_string) = string.strip_prefix("jnz") {
			let mut components = jump_not_zero_string.trim().split(' ').filter(|component| !component.is_empty());
			let value = match components.next() {
				Some(value) => value,
				None => return Err(Self::Err::ValueMissing),
			};
			let value = parse_value(value)?;
			let offset = match components.next() {
				Some(offset) => offset,
				None => return Err(Self::Err::OffsetMissing),
			};
			let offset = offset.parse::<i32>().map_err(Self::Err::ParseInt)?;
			Ok(Instruction::JumpNotZero { value, offset })
		} else {
			Err(Self::Err::UnknownInstruction)
		}
	}
}

fn parse_value(string: &str) -> Result<Value, ParseInstructionError> {
	let all_numeric = string.chars().all(char::is_numeric);
	if all_numeric {
		Ok(Value::Constant(string.parse::<i32>().map_err(ParseInstructionError::ParseInt)?))
	} else {
		Ok(Value::Register(parse_register(string)?))
	}
}

fn parse_register(string: &str) -> Result<Register, ParseInstructionError> {
	if string.len() > 1 {
		return Err(ParseInstructionError::ParseRegister(ParseRegisterError::TooLong))
	}
	let register_character = string.chars().next().unwrap();
	if !register_character.is_ascii_alphabetic() {
		return Err(ParseInstructionError::ParseRegister(ParseRegisterError::NotAsciiAlphabetic))
	} else if register_character > 'd' {
		return Err(ParseInstructionError::ParseRegister(ParseRegisterError::OutOfRange))
	}
	Ok(Register(register_character))
}

pub struct Computer {
	registers: HashMap<char, i32>,
	position: usize,
	instructions: Vec<Instruction>,
}

impl Default for Computer {
	fn default() -> Self {
		Self::new()
	}
}

impl Computer {
	pub fn new() -> Self {
		let registers = ['a', 'b', 'c', 'd'].into_iter().map(|letter| (letter, 0)).collect();
		Self { registers, position: 0, instructions: vec![] }
	}

	pub fn set_register(&mut self, register: &Register, value: i32) {
		self.registers.insert(register.0, value);
	}

	pub fn reset(&mut self) {
		self.reset_position();
		self.reset_registers();
	}

	pub fn reset_position(&mut self) {
		self.position = 0;
	}

	pub fn reset_registers(&mut self) {
		for register in self.registers.values_mut() {
			*register = 0;
		}
	}

	pub fn load_program(&mut self, instructions: &[Instruction]) {
		self.reset();
		self.instructions = instructions.iter().map(Clone::clone).collect();
	}

	pub fn is_done_executing(&self) -> bool {
		self.position + 1 > self.instructions.len()
	}

	pub fn execute(&mut self) {
		while !self.is_done_executing() {
			self.step()
		}
	}

	pub fn step(&mut self) {
		if !self.is_done_executing() {
			let instruction = &self.instructions[self.position].clone();
			self.execute_instruction(instruction);
		}
	}

	fn execute_instruction(&mut self, instruction: &Instruction) {
		match instruction {
			Instruction::Copy { value, destination } => {
				let new_value = self.read_value(value);
				self.registers.insert(destination.0, new_value);
				self.position += 1;
			},
			Instruction::Increment { destination } => {
				let value = self.read_register(destination);
				self.registers.insert(destination.0, value + 1);
				self.position += 1;
			},
			Instruction::Decrement { destination } => {
				let value = self.read_register(destination);
				self.registers.insert(destination.0, value - 1);
				self.position += 1;
			},
			Instruction::JumpNotZero { value, offset } => {
				let value = self.read_value(value);
				if value != 0 {
					if *offset < 0 {
						self.position -= (-offset) as usize;
					} else {
						self.position += *offset as usize;
					}
				} else {
					self.position += 1;
				}
			},
		}
	}

	fn read_value(&self, value: &Value) -> i32 {
		match value {
			Value::Constant(constant) => *constant,
			Value::Register(register) => self.read_register(register),
		}
	}

	fn read_register(&self, register: &Register) -> i32 {
		*self.registers.get(&register.0).expect("could not read register value")
	}

	pub fn get_registers(&self) -> &HashMap<char, i32> {
		&self.registers
	}
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;

	use super::{Instruction,Value,Register,ParseInstructionError,ParseRegisterError};

	#[test]
	fn parse_instruction_empty_string() {
		assert_eq!(Instruction::from_str(""), Err(ParseInstructionError::EmptyString));
	}

	#[test]
	fn parse_unknown_instruction() {
		assert_eq!(Instruction::from_str("unknown"), Err(ParseInstructionError::UnknownInstruction));
	}

	#[test]
	fn parse_value_missing() {
		assert_eq!(Instruction::from_str("cpy "), Err(ParseInstructionError::ValueMissing));
		assert_eq!(Instruction::from_str("cpy"), Err(ParseInstructionError::ValueMissing));
	}

	#[test]
	fn parse_register_missing() {
		assert_eq!(Instruction::from_str("cpy a"), Err(ParseInstructionError::RegisterMissing));
		assert_eq!(Instruction::from_str("cpy 1"), Err(ParseInstructionError::RegisterMissing));
	}

	#[test]
	fn parse_register_too_long() {
		assert_eq!(Instruction::from_str("cpy a ab"), Err(ParseInstructionError::ParseRegister(ParseRegisterError::TooLong)));
	}

	#[test]
	fn parse_register_not_ascii_alphabetic() {
		assert_eq!(Instruction::from_str("cpy 1 3"), Err(ParseInstructionError::ParseRegister(ParseRegisterError::NotAsciiAlphabetic)));
	}

	#[test]
	fn parse_register_out_of_range() {
		assert_eq!(Instruction::from_str("cpy 1 e"), Err(ParseInstructionError::ParseRegister(ParseRegisterError::OutOfRange)));
		assert_eq!(Instruction::from_str("cpy 1 f"), Err(ParseInstructionError::ParseRegister(ParseRegisterError::OutOfRange)));
		assert_eq!(Instruction::from_str("cpy 1 z"), Err(ParseInstructionError::ParseRegister(ParseRegisterError::OutOfRange)));
	}

	#[test]
	fn parse_copy_from_constant() {
		assert_eq!(Instruction::from_str("cpy 1 a"), Ok(Instruction::Copy { value: Value::Constant(1), destination: Register('a') }));
	}

	#[test]
	fn parse_copy_from_register() {
		assert_eq!(Instruction::from_str("cpy d b"), Ok(Instruction::Copy { value: Value::Register(Register('d')), destination: Register('b') }));
	}

	#[test]
	fn parse_increment() {
		assert_eq!(Instruction::from_str("inc a"), Ok(Instruction::Increment { destination: Register('a') }));
	}

	#[test]
	fn parse_decrement() {
		assert_eq!(Instruction::from_str("dec b"), Ok(Instruction::Decrement { destination: Register('b') }));
	}

	#[test]
	fn parse_jump_not_zero_with_constant() {
		assert_eq!(Instruction::from_str("jnz 23 -5"), Ok(Instruction::JumpNotZero { value: Value::Constant(23), offset: -5 }));
	}

	#[test]
	fn parse_jump_not_zero_with_register() {
		assert_eq!(Instruction::from_str("jnz c -5"), Ok(Instruction::JumpNotZero { value: Value::Register(Register('c')), offset: -5 }));
	}
}
