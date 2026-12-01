use std::{collections::HashMap, fs, time::Instant};

fn main() {
    let input = fs::read_to_string("./2026/day01.input.txt")
        .expect("Failed to load ./2026/day01.input.txt");

    let time = Instant::now();
    println!("{}", highest_three_product(sorted_ids(&input)));
    println!("p1: {:?}", time.elapsed());

    let time = Instant::now();
    println!("{}", lowest_three_product(sorted_ids(&input)));
    println!("p2: {:?}", time.elapsed());
}

fn sorted_ids(input: &str) -> Vec<i32> {
    let items: Vec<i32> =
        input.lines().map(|line| line.parse().unwrap()).collect();

    let mut counter: HashMap<i32, i32> = HashMap::new();

    for item in items {
        *counter.entry(item).or_default() += 1;
    }

    let mut keys = counter.keys().copied().collect::<Vec<_>>();
    keys.sort_by(|a, b| counter.get(a).unwrap().cmp(counter.get(b).unwrap()));
    keys
}

fn highest_three_product(nums: Vec<i32>) -> i32 {
    nums.iter().rev().take(3).product()
}

fn lowest_three_product(nums: Vec<i32>) -> i32 {
    nums.iter().take(3).product()
}

#[cfg(test)]
mod tests {
    #![allow(unused_imports)]
    use super::*;

    #[test]
    fn test() {
        let test_input = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

        assert_eq!(sorted_ids(test_input)[3..6], [76, 43, 57]);
        assert_eq!(lowest_three_product(sorted_ids(test_input)), 193050);
        assert_eq!(highest_three_product(sorted_ids(test_input)), 186276);

        // main();
    }
}
