use std::collections::HashMap;

impl Solution {
    pub fn minimum_card_pickup(cards: Vec<i32>) -> i32 {
        let mut last_seen = HashMap::new();
        let mut ans = i32::MAX;

        for (i, &card) in cards.iter().enumerate() {
            if let Some(&prev) = last_seen.get(&card) {
                ans = ans.min(i as i32 - prev + 1);
            }

            last_seen.insert(card, i as i32);
        }

        if ans == i32::MAX { -1 } else { ans }
    }
}
