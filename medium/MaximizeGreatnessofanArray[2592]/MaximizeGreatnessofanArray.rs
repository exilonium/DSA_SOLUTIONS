impl Solution {
    pub fn maximize_greatness(mut nums: Vec<i32>) -> i32 {
        nums.sort_unstable();

        let mut count = 0;

        for i in 0..nums.len() {
            if nums[i] > nums[count] {
                count += 1;
            }
        }

        count as i32
    }
}
