impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let mut ans = 0i64;

        for i in 0..n {
            let mut min = nums[i];
            let mut max = nums[i];

            for j in i..n {
                min = min.min(nums[j]);
                max = max.max(nums[j]);

                ans += (max - min) as i64;
            }
        }

        ans
    }
}
