use itertools::Itertools;
use std::env;

fn calc(a: Option<isize>, b: Option<isize>, op: char) -> Option<isize> {
    match (a, b, op) {
        (Some(a), Some(b), '+') => Some(a + b),
        (Some(a), Some(b), '-') if b <= a => Some(a - b),
        (Some(a), Some(b), '*') => Some(a * b),
        (Some(a), Some(b), '/') if b != 0 && a % b == 0 => Some(a / b),
        _ => None,
    }
}

fn solve(nums: [isize; 5], goal: isize) -> Option<(Vec<isize>, [char; 4])> {
    let ops = ['+', '-', '*', '/'];

    for perm in nums.iter().cloned().permutations(5) {
        for op_combo in std::iter::repeat(ops).take(4).multi_cartesian_product() {
            if calc(
                calc(
                    calc(
                        calc(
                            Some(perm[0]), Some(perm[1]), op_combo[0]
                        ), Some(perm[2]), op_combo[1]
                    ), Some(perm[3]), op_combo[2],
                ), Some(perm[4]), op_combo[3],
            ) == Some(goal)
            {
                return Some((perm, [op_combo[0], op_combo[1], op_combo[2], op_combo[3]]));
            }
        }
    }
    None
}

fn main() {
    let args: Vec<_> = env::args().collect();

    if args.len() != 7 {
        eprintln!("Usage: {} n1 n2 n3 n4 n5 goal", args[0]);
        std::process::exit(1);
    }

    let nums: [isize; 5] = args[1..6]
        .iter()
        .map(|a| a.parse().expect("Invalid number"))
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    let goal: isize = args[6].parse().expect("Invalid goal");

    match solve(nums, goal) {
        Some((perm, ops)) => {
            let expr = format!(
                "{} {} {} {} {} {} {} {} {}",
                perm[0], ops[0],
                perm[1], ops[1],
                perm[2], ops[2],
                perm[3], ops[3],
                perm[4]
            );
            println!("Found solution: {}", expr);
        }
        None => println!("No solution found."),
    }
}
