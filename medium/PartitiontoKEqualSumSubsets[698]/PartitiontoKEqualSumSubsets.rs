impl Solution {
    pub fn can_partition_k_subsets(mut nums: Vec<i32>, k: i32) -> bool {
        let sum: i32 = nums.iter().sum();

        if sum % k != 0 {
            return false;
        }

        let target = sum / k;
        nums.sort_unstable_by(|a, b| b.cmp(a));

        if nums[0] > target {
            return false;
        }

        fn dfs(nums: &[i32], used: u64, curr: i32, target: i32, k: i32) -> bool {
            if k == 1 {
                return true;
            }

            if curr == target {
                return dfs(nums, used, 0, target, k - 1);
            }

            let mut prev = -1;

            for i in 0..nums.len() {
                if used & (1 << i) != 0 || nums[i] == prev {
                    continue;
                }

                if curr + nums[i] > target {
                    continue;
                }

                if dfs(nums, used | (1 << i), curr + nums[i], target, k) {
                    return true;
                }

                prev = nums[i];

                if curr == 0 {
                    break;
                }
            }

            false
        }

        dfs(&nums, 0, 0, target, k)
    }
}
