impl Solution {
    pub fn replace_digits(s: String) -> String {
        let mut chars: Vec<char> = s.chars().collect();

        for i in (1..chars.len()).step_by(2) {
            let shift = chars[i].to_digit(10).unwrap();
            chars[i] = ((chars[i - 1] as u8) + shift as u8) as char;
        }

        chars.into_iter().collect()
    }
}