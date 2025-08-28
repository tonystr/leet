fn main() {}

pub fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
    let mut dest = nums1.to_vec();
    let mut index = 0;

    for num in nums2 {
        while index < dest.len() && dest[index] <= num {
            index += 1;
        }

        if index >= dest.len() {
            dest.push(num);
        } else {
            dest.insert(index, num);
        }
    }

    println!("🪵 dest: {:#?}", dest);

    if dest.len() % 2 == 1 {
        dest[dest.len() / 2] as f64
    } else {
        (
            dest[dest.len() / 2 - 1] as f64 +
            dest[dest.len() / 2] as f64
        ) / 2f64
    }
}

#[cfg(test)]
mod tests {
    use crate::find_median_sorted_arrays;

    #[test]
    fn median_1() -> Result<(), ()> {
        let res = find_median_sorted_arrays(vec![1], vec![]);
        assert_eq!(res, 1f64);
        Ok(())
    }

    #[test]
    fn median_256() -> Result<(), ()> {
        let res = find_median_sorted_arrays(vec![5, 6], vec![2]);
        assert_eq!(res, 5f64);
        Ok(())
    }

    #[test]
    fn median_123() -> Result<(), ()> {
        let res = find_median_sorted_arrays(vec![1, 3], vec![2]);
        assert_eq!(res, 2f64);
        Ok(())
    }

    #[test]
    fn median_1234() -> Result<(), ()> {
        let res = find_median_sorted_arrays(vec![1, 2], vec![3, 4]);
        assert_eq!(res, 2.5f64);
        Ok(())
    }
}
