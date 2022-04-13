pub struct Permutator<'a, T> {
	items: &'a [T],
	permutations_count: usize,
	permutation_index: usize,
}

impl<'a, T> Permutator<'a, T> {
	pub fn new(items: &'a [T]) -> Self {
		let permutations_count = factorial(items.len());
		Self { items, permutations_count, permutation_index: 0 }
	}
}

impl <'a, T> std::iter::Iterator for Permutator<'a,  T> {
	type Item = Vec<&'a T>;
	fn next(&mut self) -> Option<Self::Item> {
		if self.permutation_index + 1 > self.permutations_count {
			return None
		}
		let mut permutation_index = self.permutation_index;

		let mut new_items = Vec::with_capacity(self.items.len());

		let mut dividor = self.permutations_count;

		let mut copy = self.items.iter().collect::<Vec<_>>();

		for item_index in 0..self.items.len() {
				let new_item_index = if item_index + 1 < self.items.len() {
					dividor /= self.items.len() - item_index;
					let new_item_index = permutation_index / dividor;
					permutation_index %= dividor;
					new_item_index
				} else {
					permutation_index
				};
				new_items.push(copy.remove(new_item_index));
		}

		self.permutation_index += 1;
		Some(new_items)
	}
}

fn factorial(n: usize) -> usize {
	if n < 2 {
		1
	} else {
		let mut result = 1;
		for i in 2..=n {
			result *= i;
		}
		result
	}
}

#[cfg(test)]
mod tests {
	use super::factorial;

	#[test]
	fn test_factorial() {
		assert_eq!(factorial(0), 1);
		assert_eq!(factorial(1), 1);
		assert_eq!(factorial(2), 2);
		assert_eq!(factorial(3), 6);
		assert_eq!(factorial(10), 3628800);
	}
}
