use std::io::Read;

fn main() {
    let input = std::io::stdin().lines().next().unwrap().unwrap();
    let sum = input
        .split(',')
        .map(|range| {
            let (lower, upper) = range.split_once('-').unwrap();
            let (lower, upper) = (lower.parse::<u64>().unwrap(), upper.parse::<u64>().unwrap());
            (lower..upper)
                .filter(|id| {
                    let id_str = id.to_string();
                    let (start, end) = id_str.split_at(id_str.len() / 2);
                    start == end
                })
                .sum::<u64>()
        })
        .sum::<u64>();

    println!("Part 1: {}", sum);

    let sum = input
        .split(',')
        .map(|range| {
            let (lower, upper) = range.split_once('-').unwrap();
            let (lower, upper) = (lower.parse::<u64>().unwrap(), upper.parse::<u64>().unwrap());
            (lower..upper)
                .filter(|id| {
                    let id_str = id.to_string();
                    'check: for length in 1..=id_str.len() / 2 {
                        if id_str.len() % length != 0 {
                            continue 'check;
                        }
                        let (first, remainder) = id_str.split_at(length);
                        let mut remainder = remainder;
                        while remainder.len() >= length {
                            let (new_first, new_remainder) = remainder.split_at(length);
                            if new_first != first {
                                continue 'check;
                            }
                            remainder = new_remainder;
                        }
                        return true;
                    }
                    false
                })
                .sum::<u64>()
        })
        .sum::<u64>();

    println!("Part 2: {}", sum);
}
