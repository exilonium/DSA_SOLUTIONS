impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> Vec<i32> {
        let (mut a, mut b) = (0, 0);
        let (mut count_a, mut count_b) = (0, 0);

        for &num in &nums {
            if count_a > 0 && num == a {
                count_a += 1;
            } else if count_b > 0 && num == b {
                count_b += 1;
            } else if count_a == 0 {
                a = num;
                count_a = 1;
            } else if count_b == 0 {
                b = num;
                count_b = 1;
            } else {
                count_a -= 1;
                count_b -= 1;
            }
        }

        count_a = 0;
        count_b = 0;

        for &num in &nums {
            if num == a {
                count_a += 1;
            } else if num == b {
                count_b += 1;
            }
        }

        let mut result = Vec::new();

        if count_a > nums.len() / 3 {
            result.push(a);
        }

        if count_b > nums.len() / 3 {
            result.push(b);
        }

        result
    }
}
