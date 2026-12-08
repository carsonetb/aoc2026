use std::{
    collections::{HashMap, HashSet},
    panic,
};

use glam::IVec2;

#[derive(Debug, Clone)]
enum State {
    At(IVec2),
    Offset { from: String, by: IVec2 },
    Between { a: String, b: String },
    Twice { a: String, b: String },
    Equal(String),
}

impl State {
    fn variations(&self, name: String) -> Vec<(String, State)> {
        match self.clone() {
            State::At(_) => Vec::new(),
            State::Offset { from, by } => {
                vec![(
                    from,
                    State::Offset {
                        from: name,
                        by: -by,
                    },
                )]
            }
            State::Between { a, b } => {
                vec![
                    (
                        a.clone(),
                        State::Twice {
                            a: b.clone(),
                            b: name.clone(),
                        },
                    ),
                    (b, State::Twice { a, b: name }),
                ]
            }
            State::Twice { .. } => panic!(),
            State::Equal(other) => {
                vec![(other, State::Equal(name))]
            }
        }
    }
}

pub fn part2() {
    let mut input = include_str!("input")
        .split('\n')
        .map(|line| {
            let split = line.split("is").collect::<Vec<_>>();
            let name = split[0].trim().to_string();
            (
                name,
                if split[1].trim().starts_with("at") {
                    let coords = split[1].split("at").collect::<Vec<_>>()[1]
                        .split(',')
                        .collect::<Vec<_>>();
                    let x = coords[0].trim().parse::<i32>().unwrap();
                    let y = coords[1].trim().parse::<i32>().unwrap();
                    State::At(IVec2::new(x, y))
                } else if split[1].trim().starts_with("between") {
                    let between = split[1].split("between").collect::<Vec<_>>()[1]
                        .split("and")
                        .collect::<Vec<_>>();
                    let a = between[0].trim().to_string();
                    let b = between[1].trim().to_string();
                    State::Between { a, b }
                } else {
                    let split = split[1].split("from").collect::<Vec<_>>();
                    let from = split[1].trim().to_string();
                    let split = split[0].split(',').collect::<Vec<_>>();
                    let x = split[0].trim().parse::<i32>().unwrap();
                    let y = split[1].trim().parse::<i32>().unwrap();
                    State::Offset {
                        from,
                        by: IVec2::new(x, y),
                    }
                },
            )
        })
        .collect::<Vec<_>>();

    for (name, state) in input.clone() {
        input.append(dbg!(&mut state.variations(name)));
    }

    for (a_n, a_s) in &input {
        for (b_n, b_s) in &input {
            match (a_s, b_s) {
                (State::Between { a: a1, b: b1 }, State::Between { a: a2, b: b2 }) => {}
                (State::Twice { a, b }, State::Twice { a, b }) => todo!(),
                (State::Equal(_), State::Equal(_)) => todo!(),
                _ => (),
            }
        }
    }

    let input_map_vec = input
        .clone()
        .into_iter()
        .map(|(name, _)| name)
        .enumerate()
        .map(|(a, b)| (b, a))
        .collect::<Vec<_>>();

    let mut input_map = HashMap::new();
    for (name, index) in input_map_vec {
        if !input_map.contains_key(&name) {
            input_map.insert(name, vec![index]);
        } else {
            input_map.get_mut(&name).unwrap().push(index);
        }
    }

    println!("{:?}", input_map["X"]);

    let mut resolved = HashMap::new();
    //
    //     let mut stack = vec![(vec![0], input[0].0.clone())];
    //     let mut invalid = HashSet::new();
    let mut index = 0;
    'l: loop {
        // dbg!(&stack);
        // let (tries, name) = stack.last_mut().unwrap();
        // let Some(index) = tries.last() else {
        //     invalid.insert(name.clone());
        //     stack.pop();
        //     continue;
        // };
        // let (name, state) = &input[*index];
        let (name, state) = &input[index];
        let name = name.clone();
        let state = state.clone();

        //         let tries_len = tries.len();
        //
        //         if resolved.contains_key(&name) || invalid.contains(&name) {
        //             if tries.len() == 1 {
        //                 if stack.len() == 1 {
        //                     stack[0].0[0] += 1;
        //                 } else {
        //                     stack.pop();
        //                 }
        //             } else {
        //                 tries.pop();
        //             }
        //
        //             continue;
        //         }

        // if stack
        //     .iter()
        //     .skip(1)
        //     .rev()
        //     .find(|(_, past)| past == &name)
        //     .is_some()
        // {
        //     stack.last_mut().unwrap().0.pop();
        //     continue;
        // }

        match state {
            State::At(at) => {
                resolved.insert(name.clone(), at);
            }
            State::Offset { from, by } => 'arm: {
                //                 if invalid.contains(&from) {
                //                     invalid.insert(name.clone());
                //                     break 'arm;
                //                 }
                //
                //                 if input_map.get(&from).is_none() {
                //                     invalid.insert(from);
                //                     break 'arm;
                //                 }

                if let Some(from) = resolved.get(&from) {
                    resolved.insert(name.clone(), *from + by);
                }
                // } else {
                //     stack.push((input_map[&from].clone(), name.clone()));
                //     continue 'l;
                // }
            }
            State::Between { a, b } => 'arm: {
                //                 if invalid.contains(&a) || invalid.contains(&b) {
                //                     invalid.insert(name.clone());
                //                     break 'arm;
                //                 }
                //
                //                 if input_map.get(&a).is_none() {
                //                     invalid.insert(a);
                //                     break 'arm;
                //                 }
                //                 if input_map.get(&b).is_none() {
                //                     invalid.insert(b);
                //                     break 'arm;
                //                 }

                if let Some(a) = resolved.get(&a) {
                    if let Some(b) = resolved.get(&b) {
                        resolved.insert(name.clone(), (*a + *b) / 2);
                    }
                    // } else {
                    //     stack.push((input_map[&b].clone(), name.clone()));
                    //     continue 'l;
                    // }
                }
                // } else {
                //     stack.push((input_map[&a].clone(), name.clone()));
                //     continue 'l;
                // }
            }
            State::Twice { a, b } => 'arm: {
                //                 if invalid.contains(&a) || invalid.contains(&b) {
                //                     invalid.insert(name.clone());
                //                     break 'arm;
                //                 }
                //
                //                 if input_map.get(&a).is_none() {
                //                     invalid.insert(a);
                //                     break 'arm;
                //                 }
                //                 if input_map.get(&b).is_none() {
                //                     invalid.insert(b);
                //                     break 'arm;
                //                 }

                if let Some(a) = resolved.get(&a) {
                    if let Some(b) = resolved.get(&b) {
                        resolved.insert(name.clone(), *b + (*b - *a));
                    }
                    // } else {
                    //     stack.push((input_map[&b].clone(), name.clone()));
                    //     continue 'l;
                    // }
                }
                // } else {
                //     stack.push((input_map[&a].clone(), name.clone()));
                //     continue 'l;
                // }
            }
        };

        println!("{}/{}", resolved.len(), input_map.len());

        if name == "X" && resolved.contains_key(&name) {
            println!("{}", resolved["X"]);
            break;
        }

        index += 1;

        if index >= input.len() {
            index = 0;
        }

        // if tries_len == 1 {
        //     if stack.len() == 1 {
        //         stack[0].0[0] += 1;
        //     } else {
        //         stack.pop();
        //     }
        // } else {
        //     stack.last_mut().unwrap().0.pop();
        // }
    }
}
