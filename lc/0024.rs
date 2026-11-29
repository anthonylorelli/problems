// 0024. Swap Nodes in Pairs
// Problem definition: https://leetcode.com/problems/swap-nodes-in-pairs/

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
    /// Iterative in-place node rewiring.
    /// - Time Complexity: O(n)
    /// - Space Complexity: O(1) auxiliary (zero heap allocations, no recursion stack)
    ///
    /// Walks a mutable link reference `curr` across adjacent pairs, detaching
    /// `first` and `second`, re-linking `second -> first -> rest`, and advancing
    /// `curr` to `first.next`.
    pub fn swap_pairs(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut head = head;
        let mut curr = &mut head;

        while let Some(mut first) = curr.take() {
            match first.next.take() {
                Some(mut second) => {
                    first.next = second.next.take();
                    let second_ref = curr.insert(second);
                    curr = &mut second_ref.next.insert(first).next;
                }
                None => {
                    *curr = Some(first);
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

    fn check(input: &[i32], expected: &[i32]) {
        assert_eq!(
            Solution::swap_pairs(from_slice(input)),
            from_slice(expected)
        );
    }

    #[test]
    fn test_lc_case_1() {
        check(&[1, 2, 3, 4], &[2, 1, 4, 3]);
    }

    #[test]
    fn test_lc_case_2() {
        check(&[], &[]);
    }

    #[test]
    fn test_lc_case_3() {
        check(&[1], &[1]);
    }

    #[test]
    fn test_odd_length() {
        check(&[1, 2, 3], &[2, 1, 3]);
        check(&[1, 2, 3, 4, 5], &[2, 1, 4, 3, 5]);
    }
}
