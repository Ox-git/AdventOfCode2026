use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
fn main() {
    let file = BufReader::new(File::open("input/input").expect("open failed"));
    let mut chars = Vec::new();
    for line in file.lines() {
        for c in line.expect("lines failed").chars() {
            chars.push(c);
        }
    }
    //part 1
    let order: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current_index = 0;
    let mut part1_total = 0;
    for c in chars.iter() {
        let index = order.iter().position(|&x| x == *c).unwrap();
        if index > current_index {
            part1_total += index - current_index;
        } else {
            part1_total += 6 - (current_index - index);
        }
        current_index = index;
    }
    println!("Part 1: {part1_total}");

    //part 2
    let mut part2_total = 0;
    let part2_order: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut part2_increment = 0;
    for o in part2_order {
        if chars.iter().filter(|&n| *n == o).count() == 0 {
            part2_increment += 1;
        } else {
            part2_total += chars.iter().filter(|&n| *n == o).count() * 6 - part2_increment;
            part2_increment = 1;
        }
    }

    println!("Part 2: {part2_total}");
}
