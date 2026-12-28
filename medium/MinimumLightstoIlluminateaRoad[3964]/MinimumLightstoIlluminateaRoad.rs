impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut diff = vec![0; n + 1];

        // Mark existing bulb coverage
        for i in 0..n {
            let v = lights[i];

            if v > 0 {
                let l = (i as i32 - v).max(0) as usize;
                let r = (i as i32 + v).min(n as i32 - 1) as usize;

                diff[l] += 1;
                diff[r + 1] -= 1;
            }
        }

        let mut coverage = 0;
        let mut dark = 0;
        let mut ans = 0;

        for i in 0..n {
            coverage += diff[i];

            if coverage == 0 {
                dark += 1;
            } else {
                ans += (dark + 2) / 3;
                dark = 0;
            }
        }

        ans + (dark + 2) / 3
    }
}
