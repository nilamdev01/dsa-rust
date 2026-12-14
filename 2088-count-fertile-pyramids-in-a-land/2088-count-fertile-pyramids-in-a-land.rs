
impl Solution {
    pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
        let m = grid.len();
        let n = grid[0].len();

        let solve = |inverted: bool| -> i32 {
            let mut dp = vec![vec![0; n]; m];
            let mut count = 0;

            for i in 0..m {
                let row = if inverted { m - 1 - i } else { i };

                for j in 0..n {
                    if grid[row][j] == 0 {
                        continue;
                    }

                    let next_row = if inverted {
                        row + 1
                    } else {
                        row.wrapping_sub(1)
                    };

                    let left = if j > 0 && next_row < m {
                        dp[next_row][j - 1]
                    } else {
                        0
                    };

                    let mid = if next_row < m {
                        dp[next_row][j]
                    } else {
                        0
                    };

                    let right = if j + 1 < n && next_row < m {
                        dp[next_row][j + 1]
                    } else {
                        0
                    };

                    dp[row][j] = 1 + left.min(mid).min(right);

                    count += dp[row][j] - 1;
                }
            }

            count
        };

        solve(false) + solve(true)
    }
}
