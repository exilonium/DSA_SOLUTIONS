impl Solution {
    pub fn find_minimum_operations(s1: String, s2: String, s3: String) -> i32 {
        let a = s1.as_bytes();
        let b = s2.as_bytes();
        let c = s3.as_bytes();

        let mut i = 0;

        while i < a.len().min(b.len()).min(c.len()) {
            if a[i] != b[i] || b[i] != c[i] {
                break;
            }
            i += 1;
        }

        if i == 0 {
            return -1;
        }

        (a.len() + b.len() + c.len() - 3 * i) as i32
    }
}
