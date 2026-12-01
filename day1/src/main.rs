use std::collections::HashMap;
use std::fs;

fn main() {
    let input = handle_input("../tests/day1_example");
    part1(&input);
    part2(&input);
}

fn handle_input(input: &str) -> String {
    fs::read_to_string(input).unwrap()
}

fn part1(input: &str) {
    let mut map = HashMap::new();
    let mut top3 = [(0, ""), (0, ""), (0, ""), (0, "")];

    for line in input.lines() {
        let val = *map.entry(line).and_modify(|c| *c += 1).or_insert(1);

        if let Some(x) = top3.iter().position(|y| y.1 == line) {
            top3[x].0 += 1;
        } else {
            top3[0] = (val, line);
        }

        top3.sort_unstable();
    }

    println!(
        "{}",
        top3[1].1.parse::<usize>().unwrap()
            * top3[2].1.parse::<usize>().unwrap()
            * top3[3].1.parse::<usize>().unwrap()
    );
}

fn part2(input: &str) {
    let mut map = HashMap::new();
    let mut bot3 = [
        (usize::MAX, ""),
        (usize::MAX, ""),
        (usize::MAX, ""),
        (usize::MAX, ""),
    ];

    for line in input.lines() {
        let val = *map.entry(line).and_modify(|c| *c += 1).or_insert(1);

        if let Some(x) = bot3.iter().position(|y| y.1 == line) {
            bot3[x].0 += 1;
        } else if val < bot3[3].0 {
            bot3[3] = (val, line);
        }

        bot3.sort_unstable();
    }

    println!(
        "{}",
        bot3[1].1.parse::<usize>().unwrap()
            * bot3[2].1.parse::<usize>().unwrap()
            * bot3[0].1.parse::<usize>().unwrap()
    );
}
