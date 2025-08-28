fn main() {}

fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    for (i, lhs) in nums.iter().enumerate() {
        for (j, rhs) in nums[i + 1..].iter().enumerate().rev() {
            if lhs + rhs == target {
                return vec![i as i32, (i + 1 + j) as i32];
            }
        }
    }

    vec![]
}

#[cfg(test)]
mod tests {
    use crate::two_sum;

    #[test]
    fn sum_2_4() -> Result<(), ()> {
        let res = two_sum(vec![99, 2, 7, 11, 15], 9);
        assert_eq!(res, vec![1, 2]);
        Ok(())
    }
}
