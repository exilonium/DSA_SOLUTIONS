use std::collections::HashMap;

impl Solution {
    pub fn longest_arith_seq_length(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut dp = vec![HashMap::new(); n];
        let mut ans = 2;

        for i in 1..n {
            for j in 0..i {
                let diff = nums[i] - nums[j];

                let prev = *dp[j].get(&diff).unwrap_or(&1);
                let curr = prev + 1;

                dp[i].insert(diff, curr);
                ans = ans.max(curr);
            }
        }

        ans
    }
}
