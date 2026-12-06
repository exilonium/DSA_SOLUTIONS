impl Solution {
    pub fn reverse_by_type(s: String) -> String {
        let mut a: Vec<char> = s.chars().collect();
        let n = a.len();

        // Reverse letters
        let (mut l, mut r) = (0, n.saturating_sub(1));

        while l < r {
            while l < r && !a[l].is_ascii_alphabetic() {
                l += 1;
            }

            while l < r && !a[r].is_ascii_alphabetic() {
                r -= 1;
            }

            if l < r {
                a.swap(l, r);
                l += 1;
                r -= 1;
            }
        }

        // Reverse special characters
        l = 0;
        r = n.saturating_sub(1);

        while l < r {
            while l < r && a[l].is_ascii_alphabetic() {
                l += 1;
            }

            while l < r && a[r].is_ascii_alphabetic() {
                r -= 1;
            }

            if l < r {
                a.swap(l, r);
                l += 1;
                r -= 1;
            }
        }

        a.into_iter().collect()
    }
}
