        let n = nums.len();
        let mut suffix = [0; 51];
        let mut prefix = [false; 51];
        let mut right = 0;

        for &x in &nums {
            suffix[x as usize] += 1;
            if suffix[x as usize] == 1 {
                right += 1;
            }
        }

        let mut left = 0;
        let mut ans = Vec::with_capacity(n);

        for &x in &nums {
            let x = x as usize;

            if !prefix[x] {
                prefix[x] = true;
                left += 1;
            }

            suffix[x] -= 1;
            if suffix[x] == 0 {
                right -= 1;
            }

            ans.push(left - right);
        }

        ans
    }
}
