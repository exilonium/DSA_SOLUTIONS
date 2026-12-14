impl Solution {
    pub fn color_the_array(n: i32, queries: Vec<Vec<i32>>) -> Vec<i32> {
        let n = n as usize;
        let mut colors = vec![0; n];
        let mut count = 0;
        let mut ans = Vec::with_capacity(queries.len());

        for q in queries {
            let i = q[0] as usize;
            let color = q[1];

            if colors[i] != 0 {
                if i > 0 && colors[i] == colors[i - 1] {
                    count -= 1;
                }

                if i + 1 < n && colors[i] == colors[i + 1] {
                    count -= 1;
                }
            }

            colors[i] = color;

            if i > 0 && colors[i] == colors[i - 1] {
                count += 1;
            }

            if i + 1 < n && colors[i] == colors[i + 1] {
                count += 1;
            }

            ans.push(count);
        }

        ans
    }
}
