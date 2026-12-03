impl Solution {
    pub fn can_transform(start: String, result: String) -> bool {
        let s = start.as_bytes();
        let r = result.as_bytes();

        let mut i = 0;
        let mut j = 0;

        while i < s.len() || j < r.len() {
            while i < s.len() && s[i] == b'X' {
                i += 1;
            }

            while j < r.len() && r[j] == b'X' {
                j += 1;
            }

            if i == s.len() || j == r.len() {
                return i == s.len() && j == r.len();
            }

            if s[i] != r[j] {
                return false;
            }

            if s[i] == b'L' && i < j {
                return false;
            }

            if s[i] == b'R' && i > j {
                return false;
            }

            i += 1;
            j += 1;
        }

        true
    }
}
