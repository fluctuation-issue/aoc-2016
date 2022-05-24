#[derive(Debug, Eq, PartialEq)]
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
			Self::ParseRegister(parse_register_error) => match parse_register_error {
				ParseRegisterError::TooLong => write!(f, "register name is too long"),
				ParseRegisterError::NotAsciiAlphabetic => {
					write!(f, "register name must be ascii alphabetic")
				}
				ParseRegisterError::OutOfRange => write!(f, "register name is out of range"),
			},
		}
	}
}

impl std::error::Error for ParseInstructionError {}

#[derive(Debug, Eq, PartialEq)]
pub enum ParseRegisterError {
	TooLong,
	NotAsciiAlphabetic,
	OutOfRange,
}

impl std::str::FromStr for Instruction {
	type Err = ParseInstructionError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		if string.is_empty() {
			return Err(Self::Err::EmptyString);
		}
		if let Some(copy_string) = string.strip_prefix("cpy") {
			let mut components = copy_string
				.trim()
				.split(' ')
				.filter(|component| !component.is_empty());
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
			Ok(Instruction::Copy(value, register))
		} else if let Some(decrement_string) = string.strip_prefix("dec") {
			let decrement_string = decrement_string.trim();
			let destination = parse_register(decrement_string)?;
			Ok(Instruction::Decrement(destination))
		} else if let Some(increment_string) = string.strip_prefix("inc") {
			let increment_string = increment_string.trim();
			let destination = parse_register(increment_string)?;
			Ok(Instruction::Increment(destination))
		} else if let Some(jump_not_zero_string) = string.strip_prefix("jnz") {
			let mut components = jump_not_zero_string
				.trim()
				.split(' ')
				.filter(|component| !component.is_empty());
			let value = match components.next() {
				Some(value) => value,
				None => return Err(Self::Err::ValueMissing),
			};
			let value = parse_value(value)?;
			let offset = match components.next() {
				Some(offset) => offset,
				None => return Err(Self::Err::OffsetMissing),
			};
			let offset = parse_value(offset)?;
			Ok(Instruction::JumpNotZero(value, offset))
		} else if let Some(toggle_string) = string.strip_prefix("tgl") {
			let value_string = toggle_string.trim();
			let character = value_string.chars().next().unwrap();
			let value = if character.is_numeric() || character == '-' {
				Value::Constant(value_string.parse::<i32>().map_err(Self::Err::ParseInt)?)
			} else {
				Value::Register(Register(character))
			};
			Ok(Self::Toggle(value))
		} else if let Some(transmit_string) = string.strip_prefix("out") {
			let value_string = transmit_string.trim();
			let value = parse_value(value_string)?;
			Ok(Self::Transmit(value))
		} else {
			Err(Self::Err::UnknownInstruction)
		}
	}
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Instruction {
	Increment(Register),
	Decrement(Register),
	Copy(Value, Register),
	JumpNotZero(Value, Value),
	Toggle(Value),
	Transmit(Value),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Value {
	Constant(i32),
	Register(Register),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Register(pub char);

fn parse_value(string: &str) -> Result<Value, ParseInstructionError> {
	let all_numeric = string.chars().all(char::is_numeric);
	if all_numeric || string.starts_with('-') {
		Ok(Value::Constant(
			string
				.parse::<i32>()
				.map_err(ParseInstructionError::ParseInt)?,
		))
	} else {
		Ok(Value::Register(parse_register(string)?))
	}
}

fn parse_register(string: &str) -> Result<Register, ParseInstructionError> {
	if string.len() > 1 {
		return Err(ParseInstructionError::ParseRegister(
			ParseRegisterError::TooLong,
		));
	}
	let register_character = string.chars().next().unwrap();
	if !register_character.is_ascii_alphabetic() {
		return Err(ParseInstructionError::ParseRegister(
			ParseRegisterError::NotAsciiAlphabetic,
		));
	} else if register_character > 'd' {
		return Err(ParseInstructionError::ParseRegister(
			ParseRegisterError::OutOfRange,
		));
	}
	Ok(Register(register_character))
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;

	use super::{Instruction, ParseInstructionError, ParseRegisterError, Register, Value};

	#[test]
	fn parse_instruction_empty_string() {
		assert_eq!(
			Instruction::from_str(""),
			Err(ParseInstructionError::EmptyString)
		);
	}

	#[test]
	fn parse_unknown_instruction() {
		assert_eq!(
			Instruction::from_str("unknown"),
			Err(ParseInstructionError::UnknownInstruction)
		);
	}

	#[test]
	fn parse_value_missing() {
		assert_eq!(
			Instruction::from_str("cpy "),
			Err(ParseInstructionError::ValueMissing)
		);
		assert_eq!(
			Instruction::from_str("cpy"),
			Err(ParseInstructionError::ValueMissing)
		);
	}

	#[test]
	fn parse_register_missing() {
		assert_eq!(
			Instruction::from_str("cpy a"),
			Err(ParseInstructionError::RegisterMissing)
		);
		assert_eq!(
			Instruction::from_str("cpy 1"),
			Err(ParseInstructionError::RegisterMissing)
		);
	}

	#[test]
	fn parse_register_too_long() {
		assert_eq!(
			Instruction::from_str("cpy a ab"),
			Err(ParseInstructionError::ParseRegister(
				ParseRegisterError::TooLong
			))
		);
	}

	#[test]
	fn parse_register_not_ascii_alphabetic() {
		assert_eq!(
			Instruction::from_str("cpy 1 3"),
			Err(ParseInstructionError::ParseRegister(
				ParseRegisterError::NotAsciiAlphabetic
			))
		);
	}

	#[test]
	fn parse_register_out_of_range() {
		assert_eq!(
			Instruction::from_str("cpy 1 e"),
			Err(ParseInstructionError::ParseRegister(
				ParseRegisterError::OutOfRange
			))
		);
		assert_eq!(
			Instruction::from_str("cpy 1 f"),
			Err(ParseInstructionError::ParseRegister(
				ParseRegisterError::OutOfRange
			))
		);
		assert_eq!(
			Instruction::from_str("cpy 1 z"),
			Err(ParseInstructionError::ParseRegister(
				ParseRegisterError::OutOfRange
			))
		);
	}

	#[test]
	fn parse_copy_from_constant() {
		assert_eq!(
			Instruction::from_str("cpy 1 a"),
			Ok(Instruction::Copy(Value::Constant(1), Register('a')))
		);
	}

	#[test]
	fn parse_copy_from_register() {
		assert_eq!(
			Instruction::from_str("cpy d b"),
			Ok(Instruction::Copy(
				Value::Register(Register('d')),
				Register('b')
			))
		);
	}

	#[test]
	fn parse_increment() {
		assert_eq!(
			Instruction::from_str("inc a"),
			Ok(Instruction::Increment(Register('a')))
		);
	}

	#[test]
	fn parse_decrement() {
		assert_eq!(
			Instruction::from_str("dec b"),
			Ok(Instruction::Decrement(Register('b')))
		);
	}

	#[test]
	fn parse_jump_not_zero_with_constant() {
		assert_eq!(
			Instruction::from_str("jnz 23 -5"),
			Ok(Instruction::JumpNotZero(
				Value::Constant(23),
				Value::Constant(-5)
			))
		);
	}

	#[test]
	fn parse_jump_not_zero_with_register() {
		assert_eq!(
			Instruction::from_str("jnz c -5"),
			Ok(Instruction::JumpNotZero(
				Value::Register(Register('c')),
				Value::Constant(-5)
			))
		);
	}
}
