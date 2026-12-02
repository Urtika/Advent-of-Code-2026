use std::collections::HashMap;

pub fn day2_soln() {
    println!("Reading data for day 2 challenge...");
    let input = include_str!("../../data/day2_input.txt").trim();
    println!("Calculating the distance of this path...");
    let distance = calculate_distance('r', input);
    println!("Calculated distance for this path: {distance}");
    println!("Need to sort the path first for part2...");
    let sorted = sort_path(input);
    println!("Calculating the new distance of sorted path...");
    let sorted_distance = calculate_distance('r', &sorted);
    println!("Done! New distance: {sorted_distance}");
}

// maps the path 'colour' to a number representing distance
fn rainbow_map(c: char) -> Option<u32> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

// returns the distance between the number points of path
fn get_distance(curr: u32, next: u32) -> u32 {
    if next > curr {
        next - curr
    } else {
        (next + 6) - curr
    }
}

// returns maximal distal color and its index in color list
fn max_distal_color(start: char, colors: &Vec<char>) -> (char, usize) {
    let s: u32 = rainbow_map(start).unwrap();
    let mut max: char = colors[0];
    let mut max_idx = 0;
    let mut max_dist: u32 = get_distance(s, rainbow_map(max).unwrap());
    for (i, c) in colors.iter().enumerate() {
        let d = get_distance(s, rainbow_map(*c).unwrap());
        if d > max_dist {
            max = *c;
            max_dist = d;
            max_idx = i;
        }
    }
    (max, max_idx)
}

pub fn calculate_distance(start: char, path: &str) -> u32 {
    let mut mapped_path: Vec<u32> = vec![rainbow_map(start).unwrap()];
    mapped_path.extend(path.chars().map(|c| rainbow_map(c).unwrap()));
    //dbg!(&mapped_path);
    mapped_path.windows(2).map(|w| get_distance(w[0], w[1])).sum()
}


pub fn sort_path(path: &str) -> String {
    let mut result: Vec<char> = vec![];
    let mut start: char = 'r';
    let mut idx: usize;
    let mut color_count: HashMap<char, usize> = HashMap::new();
    for c in path.chars() {
        color_count.entry(c).and_modify(|counter| *counter += 1).or_insert(1);
    }
    let mut colors: Vec<char> = color_count.keys().copied().collect();
    while !colors.is_empty() {
        (start, idx) = max_distal_color(start, &colors);
        result.extend(vec![start; *color_count.get(&start).unwrap()]);
        colors.remove(idx);
    }
    result.iter().collect()
}


#[cfg(test)]
mod day2_tests {
    use super::*;

    #[test]
    fn aoc_test_path1() {
        let input = "roygbv";
        assert_eq!(calculate_distance('r', input), 11);
    }

    #[test]
    fn aoc_test_path2() {
        let input = "vbgyor";
        assert_eq!(calculate_distance('r', input), 30);
    }

    #[test]
    fn aoc_test_path3() {
        let input = "vvvvvv";
        assert_eq!(calculate_distance('r', input), 35);
    }

    #[test]
    fn aoc_test_sort1() {
        let input = "rybryb";
        assert_eq!(sort_path(input), "rrbbyy");
    }

    #[test]
    fn aoc_test_sort2() {
        let input = "vrvbvg";
        assert_eq!(sort_path(input), "rvvvbg");
    }

    #[test]
    fn aoc_test_sort_and_dist1() {
        let input = "groovyyoyo";
        let sorted = sort_path(input);
        assert_eq!(calculate_distance('r', &sorted), 55);
    }

    #[test]
    fn aoc_test_sort_and_dist2() {
        let input = "roygbvroygbvroygbv";
        let sorted = sort_path(input);
        assert_eq!(calculate_distance('r', &sorted), 103);
    }
}