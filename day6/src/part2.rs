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

pub fn analyze(corner: &(u32, Vec<u32>), map: &HashMap<u32, Vec<u32>>) -> HashMap<u32, (u32, u32)> {
    let mut scanned = HashSet::from([corner.0, corner.1[0], corner.1[1]]);
    let mut diagonals = corner.1.clone();
    let mut length = 3;
    let mut decrementing = false;
    let mut start_coord = (0, 2);

    let mut out = HashMap::from([
        (corner.0, (0, 0)),
        (corner.1[0], (0, 1)),
        (corner.1[1], (1, 0)),
    ]);

    loop {
        let mut new_diagonals = Vec::new();
        for i in 0..length {
            let coord = (start_coord.0 + i as u32, start_coord.1 - i as u32);
            let value = if i == 0 {
                find_edge(&scanned, map, diagonals[0])
            } else if i == length - 1 {
                if !decrementing {
                    find_edge(&scanned, map, diagonals[i - 1])
                } else {
                    find_edge(&scanned, map, diagonals[i + 1])
                }
            } else {
                if !decrementing {
                    find_common(&scanned, map, diagonals[i], diagonals[i - 1])
                } else {
                    find_common(&scanned, map, diagonals[i], diagonals[i + 1])
                }
            };
            out.insert(value, coord);
            scanned.insert(value);
            new_diagonals.push(value);

            if i == length - 1 && map[&value].len() == 2 {
                if !decrementing {
                    decrementing = true;
                } else {
                    return out;
                }
            }
        }
        diagonals = new_diagonals;
        if !decrementing {
            start_coord.1 += 1;
            length += 1;
        } else {
            start_coord.0 += 1;
            length -= 1;
        }
    }
}

pub fn part2() {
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

    let coords = analyze(&corners[0], &map);

    println!(
        "{:?} {:?} {:?} {:?}",
        coords[&1], coords[&2], coords[&3], coords[&2026]
    );

    // https://www.desmos.com/calculator/irjqcgiux7 to solve, point GG
}
