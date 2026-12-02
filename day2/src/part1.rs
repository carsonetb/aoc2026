use std::collections::HashMap;

pub fn part1() {
    let input = include_str!("input");

    let mut map = HashMap::new();
    map.insert('r', 0);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);

    let mut distance = 0;
    let mut pos: i32 = 0;
    for char in input.chars() {
        let new_pos = map[&char];
        let dist = if new_pos > pos {
            (new_pos - pos).abs()
        } else {
            6 - (new_pos - pos).abs()
        };
        distance += dist;
        pos = new_pos;
    }

    println!("{distance}")
}
