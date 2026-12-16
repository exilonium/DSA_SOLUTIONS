impl Solution {
    pub fn max_depth_after_split(seq: String) -> Vec<i32> {
        let mut depth = 0;

        seq.bytes()
            .map(|c| {
                if c == b'(' {
                    depth += 1;
                    depth % 2
                } else {
                    let group = depth % 2;
                    depth -= 1;
                    group
                }
            })
            .collect()
    }
}
