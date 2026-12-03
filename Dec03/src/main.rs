use std::cmp::min;
use std::fs::File;
use std::io::{BufReader, Read};

const GRID_SIZE: usize = 141;
const TREE: u8 = 35;

fn main() {
    let file = BufReader::new(File::open("input/input").expect("open failed"));
    let reader = BufReader::new(file);

    let mut grid = [[0u8; GRID_SIZE + 1]; GRID_SIZE + 1]; //grid size +1 for new line chars
    grid[0..GRID_SIZE + 1]
        .iter_mut()
        .flat_map(|chunk| chunk[0..GRID_SIZE + 1].iter_mut())
        .zip(reader.bytes())
        .for_each(|(dst, src)| {
            *dst = src.unwrap();
        });
    let mut trees = Vec::new();
    for (i, y) in grid.iter().enumerate() {
        for (j, x) in y.iter().enumerate() {
            if *x == TREE {
                trees.push((j as i32, i as i32))
            }
        }
    }
    println!("{:?}", trees);

    //part 1: naiive
    let mut part1_total = 0;
    for x in 0..GRID_SIZE - 1 {
        for y in 0..GRID_SIZE - 1 {
            for len in 1..min(GRID_SIZE - x, GRID_SIZE - y) {
                let points = vec![(x, y), (x + len, y), (x, y + len), (x + len, y + len)];
                if check_for_trees(&grid, points) {
                    part1_total += 1;
                }
            }
        }
    }
    println!("Part 1: {}", part1_total);

    //part 2
    let mut part2_total = 0;
    for source_tree in 0..trees.len() - 3 {
        let other_trees = &trees[source_tree + 1..];
        for tree in other_trees.iter() {
            let branch_size = (
                &trees[source_tree].0 - &tree.0,
                &trees[source_tree].1 - &tree.1,
            );
            let expected_a = (
                trees[source_tree].0 - branch_size.1,
                trees[source_tree].1 + branch_size.0,
            );
            let expected_b = (tree.0 - branch_size.1, tree.1 + branch_size.0);
            if other_trees.contains(&expected_a) && other_trees.contains(&expected_b) {
                part2_total += 1;
            }
        }
    }
    println!("Part 2: {}", part2_total);
}

fn check_for_trees(
    grid: &[[u8; GRID_SIZE + 1]; GRID_SIZE + 1],
    points: Vec<(usize, usize)>,
) -> bool {
    for point in points {
        if grid[point.1][point.0] != TREE {
            return false;
        }
    }
    return true;
}
