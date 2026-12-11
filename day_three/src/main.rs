struct Solution;

impl Solution {
    const DESIRED: char = '#';
    const EMPTY: char = '*';

    fn part_one(input_grid: Vec<Vec<char>>) -> usize {
        let mut count = 0;

        for (row_idx, row) in input_grid.iter().enumerate() {
            for (col_idx, element) in row.iter().enumerate() {
                if *element == Self::EMPTY {
                    continue;
                }
                // Top left is DESIRED.

                let manhattan_offset = input_grid.len() - 1;
                if input_grid[row_idx + manhattan_offset][col_idx + manhattan_offset]
                    == Self::DESIRED
                {
                    // Far corner is DESIRED. Confirm other two corners.

                    match (
                        input_grid[row_idx + manhattan_offset][col_idx],
                        input_grid[row_idx][col_idx + manhattan_offset],
                    ) {
                        (Self::DESIRED, Self::DESIRED) => count += 1,
                        _ => (),
                    }
                } else {
                    manhattan_offset
                }
            }
        }

        count
    }
}

fn main() {
    let input_grid = include_str!("../input.txt")
        .split('\n')
        .map(|row| row.chars().collect::<Vec<_>>())
        .collect::<Vec<Vec<_>>>();

    let part_one = Solution::part_one(input_grid);

    dbg!(part_one);
}
