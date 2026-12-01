use std::fs;
use std::path::PathBuf;
use std::collections::HashMap;


fn main () {
    let path = PathBuf::from("inputs/input1.txt");
    let content = fs::read_to_string(path).unwrap();
    let item_list = content
        .trim()
        .split("\n")
        .map(|num| num.trim().parse::<i32>().unwrap())
        .collect::<Vec<i32>>();

    // loop, count, sort, get top 3 
    // TODO: Come up with a faster solution ()
    let mut set = HashMap::new();
    for item in item_list {
        set.entry(item).and_modify(|n| *n += 1).or_insert(1);
    }

    let mut sorted: Vec<_> = set.iter().collect(); 
    sorted.sort_by(|a,b| b.1.cmp(&a.1));

    let solution_1 = sorted[0].0 * sorted[1].0 *sorted[2].0;
    let solution_2 = sorted[sorted.len() - 3].0 * sorted[sorted.len() - 2].0 *sorted[sorted.len() - 1].0;


    println!("Solution 1: {} \nSolution 2: {}", solution_1, solution_2);
}