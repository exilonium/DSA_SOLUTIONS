impl Solution {
    pub fn garbage_collection(garbage: Vec<String>, travel: Vec<i32>) -> i32 {
        let mut total = 0;
        let mut last = [0; 3];

        for (i, house) in garbage.iter().enumerate() {
            for &c in house.as_bytes() {
                total += 1;

                match c {
                    b'M' => last[0] = i,
                    b'P' => last[1] = i,
                    b'G' => last[2] = i,
                    _ => {}
                }
            }
        }

        for end in last {
            for i in 0..end {
                total += travel[i];
            }
        }

        total
    }
}
