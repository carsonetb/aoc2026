use std::collections::{HashMap, HashSet};

fn find_edge(scanned: &HashSet<u32>, map: &HashMap<u32, Vec<u32>>, edge: u32) -> u32 {
    for &neighbor in &map[&edge] {
        if !scanned.contains(&neighbor) && map[&neighbor].len() < 4 {
            return neighbor;
        }
    }
    panic!("No neighbor");
}

fn find_common(scanned: &HashSet<u32>, map: &HashMap<u32, Vec<u32>>, a: u32, b: u32) -> u32 {
    for &a_neighbor in &map[&a] {
        for &b_neighbor in &map[&b] {
            if a_neighbor == b_neighbor && !scanned.contains(&a_neighbor) {
                return a_neighbor;
            }
        }
    }
    panic!(
        "No common neighbor between {a} and {b}. {:?} {:?}",
        map[&a], map[&b]
    );
}

pub fn part1() {
    let input = include_str!("input")
        .split('\n')
        .map(|s| {
            let split = s.split('-').collect::<Vec<_>>();
            (
                split[0].parse::<u32>().unwrap(),
                split[1]
                    .split(',')
                    .map(|s| s.parse::<u32>().unwrap())
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();

    let mut map = HashMap::new();

    for (light, connections) in input {
        map.entry(light).or_insert(Vec::new());
        map.entry(light)
            .and_modify(|v| v.append(&mut connections.clone()));
        for &item in &connections {
            map.entry(item).or_insert(Vec::new());
            map.entry(item).and_modify(|v| v.push(light));
        }
    }

    let corners = map
        .iter()
        .filter(|(_, value)| value.len() == 2)
        .map(|(key, value)| (*key, value.clone()))
        .collect::<Vec<_>>();

    let mut scanned = HashSet::from([corners[0].0, corners[0].1[0], corners[0].1[1]]);
    let mut diagonals = corners[0].1.clone();
    let mut length = 3;
    let middle_id;

    'outer: loop {
        let mut new_diagonals = Vec::new();
        for i in 0..length {
            let value = if i == 0 {
                find_edge(&scanned, &map, diagonals[0])
            } else if i == length - 1 {
                find_edge(&scanned, &map, diagonals[i - 1])
            } else {
                find_common(&scanned, &map, diagonals[i], diagonals[i - 1])
            };
            scanned.insert(value);
            new_diagonals.push(value);

            if i == length - 1 {
                if map[&value].len() == 2 {
                    middle_id = new_diagonals[map.len().isqrt() / 2];
                    break 'outer;
                }
            }
        }
        diagonals = new_diagonals;
        length += 1;
    }

    println!("{middle_id}");
}
