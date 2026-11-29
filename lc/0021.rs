// 0021. Merge Two Sorted Lists
// Problem definition: https://leetcode.com/problems/merge-two-sorted-lists/

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub struct Solution;

impl Solution {
    /// Iterative in-place splice reusing existing `Box<ListNode>` allocations.
    /// - Time Complexity: O(m + n)
    /// - Space Complexity: O(1) auxiliary (zero heap allocations)
    ///
    /// Maintains a mutable pointer `tail` to the next link to populate, detaching
    /// the smaller head node on each step and attaching whichever list remains
    /// once either input is exhausted.
    pub fn merge_two_lists(
        list1: Option<Box<ListNode>>,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let (mut list1, mut list2) = (list1, list2);
        let mut head: Option<Box<ListNode>> = None;
        let mut tail = &mut head;

        loop {
            match (list1, list2) {
                (Some(mut n1), Some(mut n2)) => {
                    if n1.val <= n2.val {
                        list1 = n1.next.take();
                        list2 = Some(n2);
                        tail = &mut tail.insert(n1).next;
                    } else {
                        list2 = n2.next.take();
                        list1 = Some(n1);
                        tail = &mut tail.insert(n2).next;
                    }
                }
                (l1, l2) => {
                    *tail = l1.or(l2);
                    break;
                }
            }
        }

        head
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_slice(vals: &[i32]) -> Option<Box<ListNode>> {
        let mut current = None;
        for &v in vals.iter().rev() {
            current = Some(Box::new(ListNode {
                val: v,
                next: current,
            }));
        }
        current
    }

    fn check(l1: &[i32], l2: &[i32], expected: &[i32]) {
        assert_eq!(
            Solution::merge_two_lists(from_slice(l1), from_slice(l2)),
            from_slice(expected)
        );
    }

    #[test]
    fn test_lc_case_1() {
        check(&[1, 2, 4], &[1, 3, 4], &[1, 1, 2, 3, 4, 4]);
    }

    #[test]
    fn test_lc_case_2() {
        check(&[], &[], &[]);
    }

    #[test]
    fn test_lc_case_3() {
        check(&[], &[0], &[0]);
    }

    #[test]
    fn test_one_empty_and_negatives() {
        check(&[-5, -1, 3], &[], &[-5, -1, 3]);
        check(&[-10, 2], &[-3, 0, 5, 8], &[-10, -3, 0, 2, 5, 8]);
    }
}
