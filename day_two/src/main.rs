use std::collections::HashMap;

struct Solution;

impl Solution {
    /// Returns a Distance.
    fn part_one(walk_sequence: Vec<char>, mut max_usable_pattern: Vec<char>) -> usize {
        let mut cursor = 0;
        for step in walk_sequence {
            let walked_until_color = max_usable_pattern.iter().take_while(|c| **c != step);
            let mut step_distance = walked_until_color.count();
            step_distance = if step_distance == 0 { 6 } else { step_distance }; // Cover the case where we jump an entire atom.

            cursor += step_distance;
            max_usable_pattern = max_usable_pattern.split_at(step_distance).1.to_vec();
        }

        cursor
    }

    // Returns the max distance when rearranged.
    fn part_two(walk_sequence: Vec<char>, max_usable_pattern: Vec<char>) -> usize {
        let mut color_counts = HashMap::from([
            ('r', 0 as usize),
            ('o', 0),
            ('y', 0),
            ('g', 0),
            ('b', 0),
            ('v', 0),
        ]);
        for step in walk_sequence {
            color_counts.entry(step).and_modify(|c| *c += 1);
        }

        let rearranged_walk_sequence = {
            let rr = 'r'.to_string().repeat(*color_counts.get(&'r').unwrap());
            let vv = 'v'.to_string().repeat(*color_counts.get(&'v').unwrap());
            let bb = 'b'.to_string().repeat(*color_counts.get(&'b').unwrap());
            let gg = 'g'.to_string().repeat(*color_counts.get(&'g').unwrap());
            let yy = 'y'.to_string().repeat(*color_counts.get(&'y').unwrap());
            let oo = 'o'.to_string().repeat(*color_counts.get(&'o').unwrap());
            [rr, vv, bb, gg, yy, oo].concat()
        }
        .chars()
        .collect::<Vec<_>>();

        Solution::part_one(rearranged_walk_sequence, max_usable_pattern)
    }
}

fn main() {
    let walk_sequence = include_str!("../input.txt")
        .replace('\n', "")
        .chars()
        .collect::<Vec<_>>();

    let pattern_atom = "roygbv".chars().collect::<Vec<_>>();
    let max_usable_pattern = pattern_atom.repeat(6 * walk_sequence.len()); // 6 is the max distance from the starting `r` that is possible. One can check that this max is the same max from every letter to any other letter.

    let part_one = Solution::part_one(walk_sequence.clone(), max_usable_pattern.clone());
    let part_two = Solution::part_two(walk_sequence, max_usable_pattern);

    dbg!(part_one, part_two);
}
