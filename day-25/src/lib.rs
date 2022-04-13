use std::collections::HashMap;

use assembunny::{Value,Register,Instruction};

pub trait EmulatorWriter {
	fn output(&mut self, value: i32);
}

pub struct StdoutEmulatorWriter {}

impl EmulatorWriter for StdoutEmulatorWriter {
	fn output(&mut self, value: i32) {
		println!("{}", value);
	}
}

pub struct Emulator<W: EmulatorWriter> {
	instructions: Vec<Instruction>,
	instruction_index: usize,
	registers: HashMap<char, i32>,
	writer: W
}

impl<W: EmulatorWriter> Emulator<W> {
	pub fn new(instructions: &[Instruction], writer: W) -> Self {
		let registers = ['a', 'b', 'c', 'd'].into_iter().map(|character| (character, 0)).collect();
		Self { instructions: instructions.iter().map(Clone::clone).collect(), instruction_index: 0, registers, writer }
	}

	pub fn reset(&mut self) {
		self.registers = ['a', 'b', 'c', 'd'].into_iter().map(|character| (character, 0)).collect();
		self.instruction_index = 0;
	}

	pub fn execute(&mut self) {
		while !self.is_done() {
			self.step();
		}
	}

	pub fn step(&mut self) {
		if !self.is_done() {
			let instruction = self.instructions[self.instruction_index].clone();
			match instruction {
				Instruction::Increment(register) => {
					let current_value = self.get_register_value(&register);
					self.set_register(&register, current_value + 1);
					self.instruction_index += 1;
				},
				Instruction::Decrement(register) => {
					let current_value = self.get_register_value(&register);
					self.set_register(&register, current_value - 1);
					self.instruction_index += 1;
				},
				Instruction::Copy(value, destination) => {
					let value = self.get_value(&value);
					self.set_register(&destination, value);
					self.instruction_index += 1;
				},
				Instruction::JumpNotZero(value, offset) => {
					let value = self.get_value(&value);
					if value != 0 {
						let offset = self.get_value(&offset);
						self.instruction_index = self.instruction_index_with_offset(offset);
					} else {
						self.instruction_index += 1;
					}
				},
				Instruction::Transmit(value) => {
					let value = self.get_value(&value);
					self.writer.output(value);
					self.instruction_index += 1;
				},
				_ => self.instruction_index += 1,
			}
		}
	}

	pub fn is_done(&self) -> bool {
		self.instruction_index + 1 > self.instructions.len()
	}

	pub fn get_value(&self, value: &Value) -> i32 {
		match value {
			Value::Constant(constant) => *constant,
			Value::Register(register) => self.get_register_value(register),
		}
	}

	pub fn get_register_value(&self, register: &Register) -> i32 {
		*self.registers.get(&register.0).unwrap()
	}

	pub fn set_register(&mut self, target: &Register, value: i32) {
		self.registers.insert(target.0, value);
	}

	pub fn get_registers(&self) -> &HashMap<char, i32> {
		&self.registers
	}

	fn instruction_index_with_offset(&self, offset: i32) -> usize {
		if offset > 0 {
			self.instruction_index + offset as usize
		} else {
			self.instruction_index - (-offset as usize)
		}
	}
}
