use std::collections::HashMap;

pub fn day1_soln() {
    let input = include_str!("../../data/day1_input.txt");
    println!("Loaded the list of IDs for day 1!");
    println!("Calculating the 3 most common IDs...");
    let common_ids: Vec<i32> = get_n_common_or_uncommon_items(3, input, true);
    println!("Multiplying the IDs together...");
    let multiplied = common_ids.iter().fold(1, |a, b| a * b);
    println!("Done! Final solution: {multiplied}");   
    println!("Second part we get 3 most uncommon IDs...");
    let uncommon_ids: Vec<i32> = get_n_common_or_uncommon_items(3, input, false);
    println!("Multiplying the uncommon IDs together...");
    let  multiplied2 = uncommon_ids.iter().fold(1, |a, b| a * b);
    println!("Done! Final solution: {multiplied2}");
}

// items are newline separated integers
pub fn get_n_common_or_uncommon_items(n: u32, items: &str, most_common: bool) -> Vec<i32> {
    let mut counts: HashMap<i32, u32> = HashMap::new();
    for item in items.lines() {
        let i: i32 = item.trim().parse().expect("Item doesn't parse to integer!");
        counts.entry(i).and_modify(|counter| {*counter += 1}).or_insert(1);
    }
    let mut sorted: Vec<(i32, u32)> = counts.into_iter().collect();
    if most_common {
        sorted.sort_by(|a, b| b.1.cmp(&a.1));
    } else {
            sorted.sort_by(|a, b| a.1.cmp(&b.1));
    }

    let top_n = sorted.into_iter().take(n as usize).map(|(item, _)| item).collect();
    top_n
}


#[cfg(test)]
mod day1_tests {
    use super::*;

    #[test]
    fn returns_most_common_item() {
        let input = "1\n2\n3\n2\n4";
        assert_eq!(get_n_common_or_uncommon_items(1, input, true), vec![2]);
    }

    #[test]
    fn returns_least_common_item() {
        let input: &str = "1\n2\n1\n3\n3\n";
        assert_eq!(get_n_common_or_uncommon_items(1, input, false), vec![2]);
    }

    #[test]
    fn most_common_3_items_advent_input() {
        let input: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(get_n_common_or_uncommon_items(3, input, true), vec![57, 43, 76]);
    } 

    #[test]
    fn most_uncommon_3_items_advent_input() {
        let input: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(get_n_common_or_uncommon_items(3, input, false), vec![55, 45, 78]);
    } 

}