impl Solution {
    pub fn minimum_cost(s: String) -> i64 {
        let bytes = s.as_bytes();
        let n = bytes.len();
        let mut cost = 0i64;

        for i in 1..n {
            if bytes[i] != bytes[i - 1] {
                cost += (i.min(n - i)) as i64;
            }
        }

        cost
    }
}
