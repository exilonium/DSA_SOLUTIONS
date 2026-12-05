impl Solution {
    pub fn min_flips(s: String) -> i32 {
        let b = s.as_bytes();
        let n = b.len();

        let mut ones = 0;

        for &c in b {
            if c == b'1' {
                ones += 1;
            }
        }

        let zeros = n - ones;

        let mut ans = ones.min(zeros);

        let cost = if ones > 0 { ones - 1 } else { 0 };
        ans = ans.min(cost);

        if n >= 2 {
            let mut cost = 0;

            for i in 0..n {
                if i == 0 || i == n - 1 {
                    if b[i] != b'1' {
                        cost += 1;
                    }
                } else if b[i] == b'1' {
                    cost += 1;
                }
            }

            ans = ans.min(cost);
        }

        ans as i32
    }
}
