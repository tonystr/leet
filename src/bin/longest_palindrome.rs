fn main() {}

pub fn longest_palindrome(s: String) -> String {
    let chars = s.as_bytes();

    let mut res = String::new();
    let mut longest = 0;
    for i in 0..chars.len() {
        let len = check_letters_around(chars, i as isize, i as isize, 0) - 1;
        if len * 2 + 1 > longest {
            longest = len * 2 + 1;
            res = s[i - len..=i + len].into();
        }

        if i < chars.len() - 1 {
            let len = check_letters_around(chars, i as isize, (i + 1) as isize, 0);
            if len * 2 > longest {
                longest = len * 2;
                res = s[i - len + 1..=i + len].into();
            }
        }
    }

    res
}

fn check_letters_around(s: &[u8], l: isize, r: isize, level: usize) -> usize {
    if l >= 0 && r < s.len() as isize && s[l as usize] == s[r as usize] {
        check_letters_around(s, l - 1, r + 1, level + 1)
    } else {
        level
    }
}

#[cfg(test)]
mod tests {
    use crate::longest_palindrome;

    #[test]
    fn bb() -> Result<(), ()> {
        let res = longest_palindrome("cbbd".into());
        assert_eq!(res, "bb".to_string());
        Ok(())
    }

    #[test]
    fn bab() -> Result<(), ()> {
        let res = longest_palindrome("babad".into());
        assert_eq!(res, "bab".to_string());
        Ok(())
    }
}
