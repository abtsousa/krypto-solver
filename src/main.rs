use itertools::Itertools;

fn calc(a: Option<isize>, b: Option<isize>, param: char) -> Option<isize> {
    if let Some(a) = a && let Some(b) = b {
        match param {
            '+' => Some(a+b),
            '-' => if b>a {None} else {Some(a-b)},
            '*' => Some(a*b),
            '/' => if a%b !=0 {Some(0)} else {Some(a/b)},
            _ => None,
        }
    } else {
        None
    }
}

fn solve(nums: [isize;5], goal: isize) -> Option<(Vec<isize>, char, char, char, char)> {
    let params = ['+','-','*','/'];
    for param1 in params {
        for param2 in params {
            for param3 in params {
                for param4 in params {
                    for perm in nums.iter().cloned().permutations(nums.len()) {
                        if calc(calc(calc(calc(Some(perm[0]), Some(perm[1]), param1), Some(perm[2]), param2), Some(perm[3]), param3), Some(perm[4]), param4) == Some(goal) {
                            return Some((perm, param1, param2, param3, param4))
                        }
                    }
                }
            }
        }
    }
    return None
}

fn main() {
    // Get arguments from command line

    println!("Hello, world!");
}
