use std::collections::HashMap;

impl Solution {
    pub fn count_pairs(coordinates: Vec<Vec<i32>>, k: i32) -> i32 {
        let mut map = HashMap::new();
        let mut ans = 0;

        for p in coordinates {
            let (x, y) = (p[0], p[1]);

            for i in 0..=k {
                ans += map.get(&(x ^ i, y ^ (k - i))).unwrap_or(&0);
            }

            *map.entry((x, y)).or_insert(0) += 1;
        }

        ans
    }
}
