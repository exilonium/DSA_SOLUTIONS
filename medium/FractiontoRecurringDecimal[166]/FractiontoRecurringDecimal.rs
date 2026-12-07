use std::collections::HashMap;

impl Solution {
    pub fn fraction_to_decimal(numerator: i32, denominator: i32) -> String {
        if numerator == 0 {
            return "0".to_string();
        }

        let mut result = String::new();

        if (numerator < 0) ^ (denominator < 0) {
            result.push('-');
        }

        let mut num = (numerator as i64).abs();
        let den = (denominator as i64).abs();

        result.push_str(&(num / den).to_string());
        let mut remainder = num % den;

        if remainder == 0 {
            return result;
        }

        result.push('.');

        let mut map = HashMap::new();

        while remainder != 0 {
            if let Some(&pos) = map.get(&remainder) {
                result.insert(pos, '(');
                result.push(')');
                break;
            }

            map.insert(remainder, result.len());

            remainder *= 10;

            result.push_str(&(remainder / den).to_string());

            remainder %= den;
        }

        result
    }
}
