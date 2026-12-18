impl Solution {
    pub fn can_make_arithmetic_progression(mut arr: Vec<i32>) -> bool {
        arr.sort_unstable();

        let diff = arr[1] - arr[0];

        for i in 1..arr.len() - 1 {
            if arr[i + 1] - arr[i] != diff {
                return false;
            }
        }

        true
    }
}
