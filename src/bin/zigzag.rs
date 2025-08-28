fn main() {}

fn convert(s: String, num_rows: i32) -> String {
    if num_rows == 1 {
        return s
    }
    let mut rows = vec!["".to_string(); num_rows as usize];

    let mut index = 0;
    let mut dir = 1 as isize;

    for char in s.chars() {
        rows[index].push(char);
        index = (index as isize + dir) as usize;
        if index == 0 || index == num_rows as usize - 1 {
            dir *= -1;
        }
    }

    rows.join("")
}

#[cfg(test)]
mod tests {
    use crate::convert;

    #[test]
    fn paypal3() -> Result<(), ()> {
        let res = convert("PAYPALISHIRING".into(), 3);
        assert_eq!(res, "PAHNAPLSIIGYIR".to_string());
        Ok(())
    }

    #[test]
    fn paypal4() -> Result<(), ()> {
        let res = convert("PAYPALISHIRING".into(), 4);
        assert_eq!(res, "PINALSIGYAHRPI".to_string());
        Ok(())
    }

    #[test]
    fn ab() -> Result<(), ()> {
        let res = convert("AB".into(), 1);
        assert_eq!(res, "AB".to_string());
        Ok(())
    }
}
