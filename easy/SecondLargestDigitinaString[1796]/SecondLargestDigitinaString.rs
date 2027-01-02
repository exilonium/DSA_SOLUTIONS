impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let mut max = -1;
        let mut second = -1;

        for b in s.bytes() {
            if b.is_ascii_digit() {
                let d = (b - b'0') as i32;

                if d > max {
                    second = max;
                    max = d;
                } else if d < max && d > second {
                    second = d;
                }
            }
        }

        second
    }
}
