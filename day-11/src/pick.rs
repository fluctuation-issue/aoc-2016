pub fn pick_n_items<T>(items: &[T], n: usize) -> Vec<Vec<&T>> {
	let mut result = Vec::new();
	let upper_limit = 1 << items.len();
	for i in 0..upper_limit {
		if !mask_has_n_bits(i, n) {
			continue
		}
		let new_items = items.iter().enumerate().filter_map(|(index, item)| if (i >> index) & 1 == 1 {
			Some(item)
		} else {
			None
		})
		.collect::<Vec<&T>>();
		result.push(new_items);
	}
	result
}

fn mask_has_n_bits(mut mask: usize, n: usize) -> bool {
	let mut result = 0;
	while mask > 0 {
		if mask & 1 == 1 {
			result += 1;
		}
		mask >>= 1;
	}
	result == n
}

#[cfg(test)]
mod tests {
	use std::collections::HashSet;

	use super::{pick_n_items,mask_has_n_bits};

	#[test]
	fn test_mask_has_n_bits() {
		assert!(mask_has_n_bits(0, 0));
		assert!(mask_has_n_bits(1, 1));
		assert!(mask_has_n_bits(2, 1));
		assert!(mask_has_n_bits(4, 1));
		assert!(mask_has_n_bits(5, 2));
		assert!(mask_has_n_bits(7, 3));
	}

	#[test]
	fn test_pick_2_items() {
		let picked_items = pick_n_items(&[1, 2, 3, 4, 5], 2)
			.into_iter()
			.map(|i| i.into_iter().copied().collect::<Vec<_>>())
			.collect::<HashSet<_>>();
		let expected = vec![
			vec![1, 2],
			vec![1, 3],
			vec![1, 4],
			vec![1, 5],
			vec![2, 3],
			vec![2, 4],
			vec![2, 5],
			vec![3, 4],
			vec![3, 5],
			vec![4, 5],
		].into_iter().collect::<HashSet<_>>();
		assert_eq!(picked_items, expected);
	}

	#[test]
	fn test_pick_1_items() {
		let picked_items = pick_n_items(&[1, 2, 3, 4, 5], 1)
			.into_iter()
			.map(|i| i.into_iter().copied().collect::<Vec<_>>())
			.collect::<HashSet<_>>();
		let expected = vec![
			vec![1],
			vec![2],
			vec![3],
			vec![4],
			vec![5],
		].into_iter().collect::<HashSet<_>>();
		assert_eq!(picked_items, expected);
	}

	#[test]
	fn test_pick_all_items() {
		let picked_items = pick_n_items(&[1, 2, 3, 4, 5], 5)
			.into_iter()
			.map(|i| i.into_iter().copied().collect::<Vec<_>>())
			.collect::<HashSet<_>>();
		let expected = vec![
			vec![1, 2, 3, 4, 5],
		].into_iter().collect::<HashSet<_>>();
		assert_eq!(picked_items, expected);
	}

	#[test]
	fn test_pick_more_items() {
		let picked_items = pick_n_items(&[1, 2, 3, 4, 5], 6);
		assert!(picked_items.is_empty());
	}

	#[test]
	fn test_pick_zero_items() {
		let picked_items = pick_n_items(&[1, 2, 3, 4, 5], 0)
			.into_iter()
			.map(|i| i.into_iter().copied().collect::<Vec<_>>())
			.collect::<HashSet<_>>();
		let expected = vec![vec![]].into_iter().collect::<HashSet<_>>();
		assert_eq!(picked_items, expected);
	}
}
