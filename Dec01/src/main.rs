extern crate countmap;

use countmap::CountMap;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

fn main() {
    let file = File::open("input/input").expect("file not found.");
    let reader = BufReader::new(file);

    let numbers: Vec<i32> = reader
        .lines()
        .map(|line| line.unwrap().parse::<i32>().unwrap())
        .collect();
    let mut count_map: CountMap<i32, i32> = CountMap::new();
    numbers.into_iter().for_each(|x| {
        count_map.insert_or_increment(x);
    });
    let mut ordered: Vec<_> = count_map.into_iter().map(|x| (x.0, x.1)).collect();
    ordered.sort_by(|x, y| y.1.cmp(&x.1));
    let mut part1 = 1;
    let mut part2 = 1;
    let part1slice = &ordered[0..3];
    let part2slice = &ordered[ordered.len() - 3..];
    part1slice.iter().for_each(|x| {
        part1 *= x.0;
    });
    part2slice.iter().for_each(|x| {
        part2 *= x.0;
    });
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
