use std::collections::HashMap;

#[derive(Debug,Eq,PartialEq)]
pub enum FactoryRule {
	BotReceive(BotReceiveRule),
	BotGive(BotGiveRule),
}

#[derive(Debug,Eq,PartialEq)]
pub struct BotGiveRule {
	bot: usize,
	give_rule: GiveRule,
}

#[derive(Debug,Eq,PartialEq)]
pub enum ParseFactoryRuleError {
	EmptyString,
	UnknownRule,
	ParseBotGiveRule(ParseBotGiveRuleError),
	ParseBotReceiveRule(ParseBotReceiveRuleError),
}

impl std::fmt::Display for ParseFactoryRuleError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::EmptyString => write!(f, "could not parse factory rule as the input string is empty"),
			Self::UnknownRule => write!(f, "the rule is not known"),
			Self::ParseBotGiveRule(parse_bot_give_rule_error) => write!(f, "parse bot give rule error: {}", parse_bot_give_rule_error),
			Self::ParseBotReceiveRule(parse_bot_receive_rule_error) => write!(f, "parse bot receive rule error: {}", parse_bot_receive_rule_error),
		}
	}
}

impl std::error::Error for ParseFactoryRuleError {}

impl std::str::FromStr for FactoryRule {
	type Err = ParseFactoryRuleError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		if string.is_empty() {
			Err(Self::Err::EmptyString)
		}
		else if string.starts_with("bot") {
			BotGiveRule::from_str(string)
				.map(FactoryRule::BotGive)
				.map_err(ParseFactoryRuleError::ParseBotGiveRule)
		}
		else if string.starts_with("value") {
			BotReceiveRule::from_str(string)
				.map(FactoryRule::BotReceive)
				.map_err(ParseFactoryRuleError::ParseBotReceiveRule)
		}
		else {
			Err(Self::Err::UnknownRule)
		}
	}
}

#[derive(Debug,Eq,PartialEq)]
pub struct BotReceiveRule {
	chip: Chip,
	bot: usize,
}

#[derive(Debug,Eq,PartialEq)]
pub enum ParseBotReceiveRuleError {
	BotIdMissing,
	ValueMissing,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseBotReceiveRuleError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::BotIdMissing => write!(f, "the bot id is missing"),
			Self::ValueMissing => write!(f, "the chip value is missing"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
		}
	}
}

impl std::str::FromStr for BotReceiveRule {
	type Err = ParseBotReceiveRuleError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let string = string.replace("value", "");
		let components = string.split("goes to bot").filter_map(|component| {
			let component = component.trim();
			if component.is_empty() {
				None
			} else {
				Some(component.parse::<usize>())
			}
		}).collect::<Result<Vec<_>, _>>()
		.map_err(Self::Err::ParseInt)?;
		if components.is_empty() {
			Err(Self::Err::ValueMissing)
		} else if components.len() < 2 {
			Err(Self::Err::BotIdMissing)
		} else {
			Ok(Self { chip: Chip(components[0]), bot: components[1] })
		}
	}
}

#[derive(Debug,Eq,PartialEq,Clone)]
pub struct GiveRule {
	low: BotOutput,
	high: BotOutput,
}

#[derive(Debug,Eq,PartialEq)]
pub enum ParseBotGiveRuleError {
	BotIdMissing,
	LowMissing,
	HighMissing,
	ParseInt(std::num::ParseIntError),
	ParseBotOutput(ParseBotOutputError),
}

impl std::fmt::Display for ParseBotGiveRuleError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::BotIdMissing => write!(f, "the bot id is missing"),
			Self::LowMissing => write!(f, "the bot low part rule is missing"),
			Self::HighMissing => write!(f, "the bot high part rule is missing"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
			Self::ParseBotOutput(parse_bot_output_error) => write!(f, "error parsing bot output: {}", parse_bot_output_error),
		}
	}
}

impl std::str::FromStr for BotGiveRule {
	type Err = ParseBotGiveRuleError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let string = &string.trim()["bot".len()..];
		let components = string.split("gives").map(|component| component.trim()).collect::<Vec<_>>();
		if components.is_empty() {
			Err(Self::Err::BotIdMissing)
		} else if components.len() < 2 {
			Err(Self::Err::LowMissing)
		} else {
			let bot_id = components[0].parse::<usize>().map_err(Self::Err::ParseInt)?;
			let components = components[1].split("and").collect::<Vec<_>>();
			if components.is_empty() {
				Err(Self::Err::LowMissing)
			} else if components.len() < 2 {
				Err(Self::Err::HighMissing)
			} else {
				let low = BotOutput::from_str(components[0].replace("low to", "").trim()).map_err(Self::Err::ParseBotOutput)?;
				let high = BotOutput::from_str(components[1].replace("high to", "").trim()).map_err(Self::Err::ParseBotOutput)?;
				let give_rule = GiveRule { low, high };
				Ok(Self { bot: bot_id, give_rule })
			}
		}
	}
}

#[derive(Debug,Eq,PartialEq,Clone)]
pub enum BotOutput {
	Bin(usize),
	Bot(usize),
}

#[derive(Debug,Eq,PartialEq)]
pub enum ParseBotOutputError {
	ReceiverUnknown,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseBotOutputError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::ReceiverUnknown => write!(f, "the receiver is not known"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
		}
	}
}

impl std::str::FromStr for BotOutput {
	type Err = ParseBotOutputError;
	fn from_str(string: &str) -> Result<Self,Self::Err> {
		if let Some(string) = string.strip_prefix("bot") {
			let bot_id = string.trim().parse::<usize>().map_err(Self::Err::ParseInt)?;
			Ok(Self::Bot(bot_id))
		} else if let Some(string) = string.strip_prefix("output") {
			let bin_id = string.trim().parse::<usize>().map_err(Self::Err::ParseInt)?;
			Ok(Self::Bin(bin_id))
		} else {
			Err(Self::Err::ReceiverUnknown)
		}
	}
}

#[derive(Debug,Eq,PartialEq,Ord,PartialOrd,Clone)]
pub struct Chip(pub usize);

pub struct Factory {
	bot_give_rules: HashMap<usize, GiveRule>,
	bot_chips: HashMap<usize, (Option<Chip>, Option<Chip>)>,
	bin_chips: HashMap<usize, Chip>
}

impl Factory {
	pub fn new(rules: &[FactoryRule]) -> Self {
		let mut bot_give_rules = HashMap::new();
		let mut bot_chips = HashMap::<usize, (Option<Chip>, Option<Chip>)>::new();

		for rule in rules {
			match rule {
				FactoryRule::BotGive(give_rule) => { bot_give_rules.insert(give_rule.bot, give_rule.give_rule.clone()); },
				FactoryRule::BotReceive(receive_rule) => {
					match bot_chips.get_mut(&receive_rule.bot) {
						Some(chips) => {
							let (a, b) = chips;
							if a.is_some() && b.is_some() {
								panic!("robot can not have more than 2 chips");
							} else if a.is_some() {
								*chips = (a.clone(), Some(receive_rule.chip.clone()));
							} else {
								panic!("robot should have received a chip already");
							}
						},
						None => { bot_chips.insert(receive_rule.bot, (Some(receive_rule.chip.clone()), None)); }
					}
				},
			}
		}

		let bin_chips = HashMap::new();
		Self { bot_give_rules, bot_chips, bin_chips }
	}

	pub fn get_bot_chips(&self) -> &HashMap<usize, (Option<Chip>, Option<Chip>)> {
		&self.bot_chips
	}

	pub fn get_bin_chips(&self) -> &HashMap<usize, Chip> {
		&self.bin_chips
	}

	pub fn process_handings(&mut self) {
		let mut bots_needing_to_compare_chips = Vec::new();
		for (bot_id, (chip_a, chip_b)) in &self.bot_chips {
			if chip_a.is_some() && chip_b.is_some() {
				bots_needing_to_compare_chips.push(*bot_id);
			}
		}

		for bot_id in bots_needing_to_compare_chips {
			let (chip_a, chip_b) = self.bot_chips.remove(&bot_id).unwrap();
			let chip_a = chip_a.unwrap();
			let chip_b = chip_b.unwrap();
			self.bot_chips.insert(bot_id, (None, None));

			let give_rule = self.bot_give_rules.get(&bot_id).expect("bot give rule not found").clone();
			if chip_a < chip_b {
				self.add_chip_to_output(&chip_a, &give_rule.low);
				self.add_chip_to_output(&chip_b, &give_rule.high);
			} else {
				self.add_chip_to_output(&chip_b, &give_rule.low);
				self.add_chip_to_output(&chip_a, &give_rule.high);
			}
		}
	}

	fn add_chip_to_output(&mut self, chip: &Chip, output: &BotOutput) {
		match output {
			BotOutput::Bin(bin_id) => self.add_chip_to_bin(chip, *bin_id),
			BotOutput::Bot(bot_id) => self.add_chip_to_bot(chip, *bot_id),
		}
	}

	fn add_chip_to_bot(&mut self, chip: &Chip, bot_id: usize) {
		match self.bot_chips.get_mut(&bot_id) {
			Some(chips) => {
				let (chip_a, chip_b) = chips;
				if chip_a.is_some() && chip_b.is_some() {
					panic!("bot has already two chips");
				} else if chip_a.is_none() {
					panic!("first chip should already be some");
				}
				*chip_b = Some(chip.clone());
			},
			None => { self.bot_chips.insert(bot_id, (Some(chip.clone()), None)); },
		}
	}

	fn add_chip_to_bin(&mut self, chip: &Chip, bin_id: usize) {
		match self.bin_chips.get(&bin_id) {
			Some(_) => panic!("bin is already full"),
			None => { self.bin_chips.insert(bin_id, chip.clone()); },
		}
	}
}

#[cfg(test)]
mod tests {
	use std::str::FromStr;

	use super::{FactoryRule,ParseFactoryRuleError,BotReceiveRule,ParseBotReceiveRuleError,BotGiveRule,BotOutput,GiveRule};

	#[test]
	fn test_parse_factory_rule_empty_string() {
		assert_eq!(FactoryRule::from_str(""), Err(ParseFactoryRuleError::EmptyString));
	}

	#[test]
	fn test_parse_factory_rule_unknown_rule() {
		assert_eq!(FactoryRule::from_str("test unknown"), Err(ParseFactoryRuleError::UnknownRule));
	}

	#[test]
	fn test_parse_bot_receive_rule_value_missing() {
		assert_eq!(BotReceiveRule::from_str("value goes to bot"), Err(ParseBotReceiveRuleError::ValueMissing));
	}

	#[test]
	fn test_parse_bot_receive_rule_bot_id_missing() {
		assert_eq!(BotReceiveRule::from_str("value 32 goes to bot"), Err(ParseBotReceiveRuleError::BotIdMissing));
	}

	#[test]
	fn test_parse_bot_give_rule() {
		let parsed_factory_rule = FactoryRule::from_str("bot 200 gives low to bot 40 and high to bot 141");
		let expected_rule = FactoryRule::BotGive(BotGiveRule {
			bot: 200,
			give_rule: GiveRule { low: BotOutput::Bot(40), high: BotOutput::Bot(141) }
		});
		assert_eq!(parsed_factory_rule, Ok(expected_rule));

		let parsed_factory_rule = FactoryRule::from_str("bot 200 gives low to bot 40 and high to output 141");
		let expected_rule = FactoryRule::BotGive(BotGiveRule {
			bot: 200,
			give_rule: GiveRule { low: BotOutput::Bot(40), high: BotOutput::Bin(141) }
		});
		assert_eq!(parsed_factory_rule, Ok(expected_rule));

		let parsed_factory_rule = FactoryRule::from_str("bot 200 gives low to output 40 and high to bot 141");
		let expected_rule = FactoryRule::BotGive(BotGiveRule {
			bot: 200,
			give_rule: GiveRule { low: BotOutput::Bin(40), high: BotOutput::Bot(141) }
		});
		assert_eq!(parsed_factory_rule, Ok(expected_rule));
	}
}
