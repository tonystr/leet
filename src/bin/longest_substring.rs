use std::collections::VecDeque;


fn main() {

}

fn length_of_longest_substring(string: String) -> i32 {
    let mut window = VecDeque::new();
    let mut max_len = 0;

    for c in string.chars() {
        while window.contains(&c) {
            window.pop_front();
        }

        window.push_back(c);
        max_len = max_len.max(window.len());
    }

    max_len as i32
}

fn longest_unique_substring(string: &str) -> String {
    let mut longest: String = "".into();
    let mut current: String = "".into();

    for char in string.chars() {
        if current.find(|c| c == char).is_some() {
            if current.len() > longest.len() {
                longest = current.clone();
            }
            current = "".into();
        } 
        current.push(char);
    }
    
    if current.len() > longest.len() {
        longest = current;
    }

    longest
}

#[cfg(test)]
mod tests {
    use crate::{length_of_longest_substring, longest_unique_substring};

    #[test]
    fn string_abcabcbb() -> Result<(), ()> {
        let res = longest_unique_substring("abcabcbb");
        assert_eq!(res, "abc", "strings did not match");
        Ok(())
    }

    #[test]
    fn string_bbbbb() -> Result<(), ()> {
        let res = longest_unique_substring("bbbbb");
        assert_eq!(res, "b", "strings did not match");
        Ok(())
    }

    #[test]
    fn string_pwwkew() -> Result<(), ()> {
        let res = longest_unique_substring("pwwkew");
        assert_eq!(res, "wke", "strings did not match");
        Ok(())
    }

    #[test]
    fn string_space() -> Result<(), ()> {
        let res = length_of_longest_substring(" ".into());
        assert_eq!(res, 1, "strings did not match");
        Ok(())
    }

    #[test]
    fn string_dvdf() -> Result<(), ()> {
        let res = length_of_longest_substring("dvdf".into());
        assert_eq!(res, 3, "strings did not match");
        Ok(())
    }
}
