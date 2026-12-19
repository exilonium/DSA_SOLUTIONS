impl Solution {
    pub fn get_lucky(s: String, k: i32) -> i32 {
        let mut sum = 0;

        for c in s.bytes() {
            let digit = (c - b'a' + 1) as i32;
            sum += digit / 10 + digit % 10;
        }

        for _ in 1..k {
            let mut n = sum;
            sum = 0;

            while n > 0 {
                sum += n % 10;
                n /= 10;
            }
        }

        sum
    }
}
