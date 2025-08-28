#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode {
            val,
            next: None,
        }
    }

    fn try_from_vec(vec: &Vec<i32>) -> Option<Box<Self>> {
        let mut iter = vec.iter();

        let first_val = iter.next()?;
        let mut head = Box::new(ListNode::new(*first_val));

        let mut current = &mut head;
        for &val in iter {
            current.next = Some(Box::new(ListNode::new(val)));
            current = current.next.as_mut().unwrap();
        }

        Some(head)
    }
}

fn main() {
    println!("Hello, world!");
}

fn add_two_numbers(l1: Option<Box<ListNode>>, l2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    if l1.is_none() && l2.is_none() {
        return None;
    }

    let mut head = ListNode::new(0);
    let mut prev = &mut head;
    let mut carry: i32 = 0;

    let mut left = l1;
    let mut right = l2;

    while left.is_some() || right.is_some() || carry > 0 {
        let lhs = left.as_ref().map(|node| node.val).unwrap_or(0);
        let rhs = right.as_ref().map(|node| node.val).unwrap_or(0);

        let res = carry + lhs + rhs;
        // println!("{} + {} + {} = {}", carry, lhs, rhs, res);
        let current = ListNode::new(res % 10);
        
        if res >= 10 {
            carry = (res as u32 / 10) as i32;
        } else {
            carry = 0;
        }

        prev.next = Some(Box::new(current));
        prev = prev.next.as_mut().unwrap();
        left = left.and_then(|node| node.next);
        right = right.and_then(|node| node.next);
    }

    return head.next;
}

#[cfg(test)]
mod tests {
    use crate::{add_two_numbers, ListNode};

    #[test]
    fn add_basic_numbers() -> Result<(), ()> {
        let l1 = ListNode::try_from_vec(&vec![2, 4, 3]);
        let l2 = ListNode::try_from_vec(&vec![5, 6, 4]);
        let sum = ListNode::try_from_vec(&vec![7, 0, 8]);

        let res = add_two_numbers(l1, l2);

        let mut l_node = res.as_ref();
        let mut r_node = sum.as_ref();

        while let (Some(left), Some(right)) = (l_node, r_node) {
            assert_eq!(left.val, right.val, "Values do not match");

            l_node = left.next.as_ref();
            r_node = right.next.as_ref();
        }

        assert!(l_node.is_none() && r_node.is_none(), "One number is larger than the other");

        Ok(())
    }

    #[test]
    fn add_varying_numbers() -> Result<(), ()> {
        let l1 = ListNode::try_from_vec(&vec![2, 4, 9]);
        let l2 = ListNode::try_from_vec(&vec![5, 6, 4, 9]);
        let sum = ListNode::try_from_vec(&vec![7, 0, 4, 0, 1]);

        let res = add_two_numbers(l1, l2);

        let mut l_node = res.as_ref();
        let mut r_node = sum.as_ref();

        while let (Some(left), Some(right)) = (l_node, r_node) {
            assert_eq!(left.val, right.val, "Values do not match");

            l_node = left.next.as_ref();
            r_node = right.next.as_ref();
        }

        assert!(l_node.is_none() && r_node.is_none(), "One number is larger than the other");

        Ok(())
    }
}
