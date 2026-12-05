use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

fn main() {
    let file = File::open("input/input").expect("file not found");
    let reader = BufReader::new(file);

    let file2 = File::open("input/input2").expect("file not found");
    let reader2 = BufReader::new(file2);

    let mut part1_total = 0;
    let mut part2_total = 0;

    for line in reader.lines() {
        let line_chars = &line.expect("Error reading line").chars().collect();
        let shortest = get_shortest_chars(line_chars);
        part1_total += shortest.len();
        println!("{:?} - {:?}", &line_chars, shortest);
    }
    for line in reader2.lines() {
        let line_chars = &line.expect("Error reading line").chars().collect();
        let shortest = get_shortest_chars(line_chars);
        part2_total += shortest.len();
    }
    println!("Part 1 total {part1_total}");
    println!("Part 2 total {part2_total}");
}

fn get_shortest_chars(goal: &Vec<char>) -> Vec<char> {
    for p in 1..=goal.len() {
        let mut pattern = vec!['?'; p];
        let mut valid_pattern = true;
        for (i, &c) in goal.iter().enumerate() {
            let slot = &mut pattern[i % p];
            if c != '?' {
                if *slot == '?' {
                    *slot = c;
                } else if *slot != c {
                    valid_pattern = false;
                    break;
                }
            }
        }
        if valid_pattern {
            return pattern.into_iter().collect();
        }
    }
    //I guess just return the goal
    return goal.clone();
}
