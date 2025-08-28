fn main() {}

pub fn reverse(x: i32) -> i32 {
    if x == 0 {
        return 0;
    }
    let Some(abs) = x.checked_abs() else {
        return 0;
    };
    let digits = abs.ilog10();
    let mut num: i32 = 0;

    for i in 0..=digits {
        let digit = (x / 10i32.pow(i)) % 10;

        let Some(mult) = digit.checked_mul(10i32.pow(digits - i)) else {
            return 0;
        };
        let Some(added) = num.checked_add(mult) else {
            return 0;
        };
        num = added;
    }

    num
}

#[cfg(test)]
mod tests {
    use crate::reverse;

    #[test]
    fn reverse_123() -> Result<(), ()> {
        let res = reverse(123i32);
        assert_eq!(res, 321i32);
        Ok(())
    }

    #[test]
    fn reverse_n123() -> Result<(), ()> {
        let res = reverse(-123i32);
        assert_eq!(res, -321i32);
        Ok(())
    }

    #[test]
    fn reverse_120() -> Result<(), ()> {
        let res = reverse(120i32);
        assert_eq!(res, 21i32);
        Ok(())
    }

    #[test]
    fn reverse_1534236469() -> Result<(), ()> {
        let res = reverse(1534236469i32);
        assert_eq!(res, 0i32);
        Ok(())
    }
}
