
impl Solution {

    // Approach 1: Brute Force
    // Time: O(n), Space: O(1)

    // pub fn search(nums: Vec<i32>, target: i32) -> i32 {
    //     for i in 0..nums.len() {
    //         if nums[i] == target {
    //             return i as i32;
    //         }
    //     }
    //     -1
    // }


    // Approach 2: Recursive Binary Search
    // Time: O(log n), Space: O(log n)

    fn bin_search(nums: &[i32], target: i32, st: i32, end: i32) -> i32 {
        if st > end {
            return -1;
        }

        let mid = st + (end - st) / 2;

        if nums[mid as usize] == target {
            return mid;
        }

        if nums[mid as usize] > target {
            return Self::bin_search(nums, target, st, mid - 1);
        }

        Self::bin_search(nums, target, mid + 1, end)
    }


    // pub fn search(nums: Vec<i32>, target: i32) -> i32 {
    //     Self::bin_search(&nums, target, 0, nums.len() as i32 - 1)
    // }


    // Approach 3: Iterative Binary Search
    // Time: O(log n), Space: O(1)

    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let mut st: i32 = 0;
        let mut end = nums.len() as i32 - 1;

        while st <= end {
            let mid = st + (end - st) / 2;

            if nums[mid as usize] == target {
                return mid;
            }
            else if nums[mid as usize] < target {
                st = mid + 1;
            }
            else {
                end = mid - 1;
            }
        }

        -1
    }
}
