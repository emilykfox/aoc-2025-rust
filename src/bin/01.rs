use std::io::stdin;

fn main() {
    let mut num_zeroes = 0;
    let mut num_passes = 0;
    let mut current = 50i32;
    for instruction in stdin().lines().map_while(Result::ok) {
        let (direction, amount) = instruction.split_at(1);
        let amount = amount.parse::<i32>().unwrap();
        let full_rotations = amount / 100;
        num_passes += full_rotations;
        match direction.chars().next().unwrap() {
            'L' => {
                let old_rem = current.rem_euclid(100);
                current -= amount;
                let new_rem = current.rem_euclid(100);
                if new_rem > old_rem {
                    num_passes += 1;
                }
            }
            'R' => {
                let old_rem = current.rem_euclid(100);
                current += amount;
                let new_rem = current.rem_euclid(100);
                if new_rem < old_rem {
                    num_passes += 1;
                }
            }
            _ => panic!("invalid rotation direction"),
        }
        if current % 100 == 0 {
            num_zeroes += 1;
        }
    }

    println!("Part 1: {}", num_zeroes);
    println!("Part 2: {}", num_passes);
}
