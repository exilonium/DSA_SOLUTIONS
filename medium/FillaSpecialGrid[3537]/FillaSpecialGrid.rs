impl Solution {
    pub fn special_grid(n: i32) -> Vec<Vec<i32>> {
        let size = 1 << n;
        let mut grid = vec![vec![0; size]; size];
        let mut count = 0;

        fn fill(grid: &mut Vec<Vec<i32>>, r: usize, c: usize, size: usize, count: &mut i32) {
            if size == 1 {
                grid[r][c] = *count;
                *count += 1;
                return;
            }

            let half = size / 2;

            // Top-right
            fill(grid, r, c + half, half, count);

            // Bottom-right
            fill(grid, r + half, c + half, half, count);

            // Bottom-left
            fill(grid, r + half, c, half, count);

            // Top-left
            fill(grid, r, c, half, count);
        }

        fill(&mut grid, 0, 0, size, &mut count);
        grid
    }
}
