use std::collections::HashMap;

impl Solution {
    pub fn partition_labels(s: String) -> Vec<i32> {
        let bytes = s.as_bytes();
        let mut last = HashMap::new();

        for (i, &c) in bytes.iter().enumerate() {
            last.insert(c, i);
        }

        let mut res = Vec::new();
        let mut start = 0;
        let mut end = 0;

        for (i, &c) in bytes.iter().enumerate() {
            end = end.max(last[&c]);

            if i == end {
                res.push((end - start + 1) as i32);
                start = i + 1;
            }
        }

        res
    }
}
