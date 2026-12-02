use std::collections::{HashMap, HashSet};

fn dist(pos: i32, new_pos: i32) -> i32 {
    if new_pos > pos {
        (new_pos - pos).abs()
    } else {
        6 - (new_pos - pos).abs()
    }
}

pub fn part2() {
    let input = include_str!("input");

    let mut map = HashMap::new();
    map.insert('r', 0);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);

    let mut used = HashSet::new();

    let mut distance = 0;
    let mut pos: i32 = 0;
    loop {
        let mut max = None;
        let mut max_distance = 0;
        let mut max_pos = 0;
        for j in 0..input.len() {
            let char = input.chars().nth(j).unwrap();
            let potential = map[&char];
            let dist = dist(pos, potential);
            if !used.contains(&j) && dist > max_distance {
                max = Some(j);
                max_distance = dist;
                max_pos = potential;
            }
        }
        if max == None {
            break;
        }
        used.insert(max.unwrap());
        distance += max_distance;
        pos = max_pos;
    }

    println!("{distance}");
}
