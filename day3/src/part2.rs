use std::collections::HashSet;

fn exists(input: &Vec<Vec<bool>>, p: (i32, i32)) -> bool {
    p.0 >= 0
        && p.0 < input[0].len() as i32
        && p.1 >= 0
        && p.1 < input.len() as i32
        && input[p.1 as usize][p.0 as usize]
}

pub fn part2() {
    let input = include_str!("input")
        .split('\n')
        .map(|s| {
            s.chars()
                .map(|c| if c == '#' { true } else { false })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut scanned = HashSet::new();

    let mut squares = 0;
    for tlx in 0..input[0].len() {
        for tly in 0..input.len() {
            let tl = (tlx as i32, tly as i32);

            if !exists(&input, tl) {
                continue;
            }

            for trx in 0..input[0].len() {
                for _try in 0..input.len() {
                    let tr = (trx as i32, _try as i32);

                    if tl == tr || !exists(&input, tr) {
                        continue;
                    }

                    let diff = (tr.0 - tl.0, tr.1 - tl.1);
                    let br = (tr.0 - diff.1, tr.1 + diff.0);
                    let bl = (br.0 - diff.0, br.1 - diff.1);

                    let mut points = vec![tl, tr, bl, br];
                    points.sort();
                    if exists(&input, tl)
                        && exists(&input, tr)
                        && exists(&input, br)
                        && exists(&input, bl)
                        && !scanned.contains(&points)
                    {
                        scanned.insert(points);
                        squares += 1;
                    }
                }
            }
        }
    }

    println!("{squares}");
}
