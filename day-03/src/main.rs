struct Triangle {
	a: u32,
	b: u32,
	c: u32,
}

impl Triangle {
	fn is_possible(&self) -> bool {
		let mut components = [self.a, self.b, self.c];
		components.sort_unstable();
		components[0] + components[1] > components[2]
	}
}

#[derive(Debug)]
enum ParseTriangleError {
	EmptyString,
	ComponentMissing,
	ParseInt(std::num::ParseIntError)
}

impl std::fmt::Display for ParseTriangleError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::EmptyString => write!(f, "the string is empty"),
			Self::ComponentMissing => write!(f, "not enough components"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseTriangleError {}

impl std::convert::TryFrom<std::string::String> for Triangle {
	type Error = ParseTriangleError;
	fn try_from(string: String) -> Result<Self, Self::Error> {
		if string.is_empty() {
			return Err(Self::Error::EmptyString)
		}
		let components = string.split_whitespace().collect::<Vec<_>>();
		if components.len() < 3 {
			return Err(Self::Error::ComponentMissing)
		}
		let components = components.into_iter()
			.map(|component| component.parse::<u32>())
			.collect::<Result<Vec<u32>,_>>()
			.map_err(Self::Error::ParseInt)?;
		Ok(Self { a: components[0], b: components[1], c: components[2] })
	}
}

fn part_1(triangles: &[Triangle]) -> usize {
	triangles.iter().filter(|triangle| triangle.is_possible()).count()
}

fn reorganize_triangles(triangles: &[Triangle]) -> Vec<Triangle> {
	assert_eq!(triangles.len() % 3, 0);
	triangles.chunks(3).flat_map(|triangles| {
		assert!(triangles.len() == 3);
		vec![
		Triangle { a: triangles[0].a, b: triangles[1].a, c: triangles[2].a },
		Triangle { a: triangles[0].b, b: triangles[1].b, c: triangles[2].b },
		Triangle { a: triangles[0].c, b: triangles[1].c, c: triangles[2].c },
	]
	}).collect()
}

fn part_2(triangles: &[Triangle]) -> usize {
	reorganize_triangles(triangles).into_iter().filter(|triangle| triangle.is_possible()).count()
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let triangles: Vec<Triangle> = lines.map(|line| Ok(Triangle::try_from(line?)?)).collect::<aoc_utils::Result<Vec<Triangle>>>()?;
	let possible_triangles = part_1(&triangles);
	println!("{} triangles are possible.", aoc_utils::output::highlight(possible_triangles));
	let possible_triangles = part_2(&triangles);
	println!("{} triangles are possible.", aoc_utils::output::highlight(possible_triangles));
	Ok(())
}
