impl Solution {
    pub fn check_palindrome_formation(a: String, b: String) -> bool {
        fn check(a: &[u8], b: &[u8]) -> bool {
            let (mut l, mut r) = (0, a.len() - 1);

            while l < r && a[l] == b[r] {
                l += 1;
                r -= 1;
            }

            fn is_palindrome(s: &[u8], mut l: usize, mut r: usize) -> bool {
                while l < r {
                    if s[l] != s[r] {
                        return false;
                    }
                    l += 1;
                    r -= 1;
                }
                true
            }

            is_palindrome(a, l, r) || is_palindrome(b, l, r)
        }

        let a = a.as_bytes();
        let b = b.as_bytes();

        check(a, b) || check(b, a)
    }
}
