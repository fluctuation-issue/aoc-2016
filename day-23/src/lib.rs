use std::collections::HashMap;

use assembunny::{Instruction,Value,Register};

#[derive(Debug)]
struct ToggableInstruction {
	instruction: Instruction,
	toggled: bool,
}

impl ToggableInstruction {
	fn from_instruction(instruction: &Instruction) -> Self {
		Self { instruction: instruction.clone(), toggled: false }
	}
}

pub struct Emulator {
	instruction_index: usize,
	instructions: Vec<ToggableInstruction>,
	registers: HashMap<char, i32>,
}

impl Emulator {
	pub fn from_instructions(instructions: &[Instruction]) -> Self {
		let registers: HashMap<char, i32> = ['a', 'b', 'c', 'd'].into_iter().map(|register| (register, 0)).collect();
		Self { instruction_index: 0, instructions: instructions.iter().map(ToggableInstruction::from_instruction).collect(), registers }
	}

	pub fn is_done(&self) -> bool {
		self.instruction_index + 1 > self.instructions.len()
	}

	pub fn execute(&mut self) {
		while !self.is_done() {
			self.step();
		}
	}

	pub fn step(&mut self) {
		let a = self.registers.get(&'a').unwrap();
		let b = self.registers.get(&'b').unwrap();
		let c = self.registers.get(&'c').unwrap();
		let d = self.registers.get(&'d').unwrap();
		eprintln!("{}: a {} / b {} / c {} / d {}", self.instruction_index, a, b, c, d);

		if !self.is_done() {
			let instruction = self.instructions[self.instruction_index].instruction.clone();
			if !self.instructions[self.instruction_index].toggled {
				self.step_regular_instruction(instruction);
			} else {
				self.step_toggled_instruction(instruction);
			}
		}
	}

	fn step_regular_instruction(&mut self, instruction: Instruction) {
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
				self.set_register(&destination, self.get_value(&value));
				self.instruction_index += 1;
			},
			Instruction::JumpNotZero(value, offset_value) => {
				if self.get_value(&value) != 0 {
					let offset = self.get_value(&offset_value);
					self.instruction_index = self.instruction_index_with_offset(offset)
				} else {
					self.instruction_index += 1;
				}
			},
			Instruction::Toggle(value) => {
				let offset = self.get_value(&value);
				let is_offset_invalid = (offset < 0 && -offset as usize > self.instruction_index) || (offset > 0 && offset as usize + self.instruction_index + 1 > self.instructions.len());
				if  !is_offset_invalid {
					let target_index = self.instruction_index_with_offset(offset);
					self.instructions[target_index].toggled = !self.instructions[target_index].toggled;
				}
				self.instruction_index += 1;
			},
			Instruction::Transmit(_) => (),
		}
	}

	fn step_toggled_instruction(&mut self, instruction: Instruction) {
		 match instruction {
				Instruction::Increment(register) => {
					let current_value = self.get_register_value(&register);
					self.set_register(&register, current_value - 1);
					self.instruction_index += 1;
				},
				Instruction::Decrement(register) => {
					let current_value = self.get_register_value(&register);
					self.set_register(&register, current_value + 1);
					self.instruction_index += 1;
				},
				Instruction::Copy(value, register) => {
					if self.get_value(&value) != 0 {
						let offset = self.get_register_value(&register);
						self.instruction_index = self.instruction_index_with_offset(offset)
					} else {
						self.instruction_index += 1;
					}
				},
				Instruction::JumpNotZero(value, offset_value) => {
					match offset_value {
						Value::Constant(_) => (),
						Value::Register(destination) => self.set_register(&destination, self.get_value(&value)),
					}
					self.instruction_index += 1;
				},
				Instruction::Toggle(value) => {
					match value {
						Value::Constant(_) => (),
						Value::Register(register) => {
							let current_value = self.get_register_value(&register);
							self.set_register(&register, current_value + 1);
						},
					}
					self.instruction_index += 1;
				},
				Instruction::Transmit(_) => ()
			}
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

	fn get_value(&self, value: &Value) -> i32 {
		match value {
			Value::Constant(value) => *value,
			Value::Register(register) => self.get_register_value(register),
		}
	}

	fn get_register_value(&self, register: &Register) -> i32 {
		*self.registers.get(&register.0).unwrap()
	}

	pub fn set_register(&mut self, register: &Register, value: i32) {
		self.registers.insert(register.0, value);
	}
}
