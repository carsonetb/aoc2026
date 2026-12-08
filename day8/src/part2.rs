pub fn part2() {
    let seed = "abcde";
    let start = 60;
    let length = 8;
    let pattern_start = 14142136 as usize;
    let pattern_length = 14142136 as usize;
    let billionth =
        100000000000000 - (pattern_start.pow(2) / 2 + pattern_start / 2 + seed.len() - 14142136);
    dbg!(billionth);

    let mut password = seed.chars().collect::<Vec<_>>();

    let mut index = 0;
    let mut chars_index = 0;
    loop {
        if chars_index * 2 > password.len() {
            let mut chars = password[index..=index * 2]
                .to_vec()
                .into_iter()
                .rev()
                .collect::<Vec<_>>();
            // dbg!(chars.len());
            password.append(&mut chars);
            index += 1;
        }

        // println!("{}", (chars_index as f32 / pattern_start as f32) * 100.0);

        if chars_index == pattern_start * 2 {
            break;
        }
        chars_index += 1;
    }

    let pattern = password[pattern_start..=pattern_start + pattern_length]
        .iter()
        .rev()
        .cloned()
        .collect::<Vec<_>>();
    dbg!(pattern.len());
    dbg!(password.len());
    let x = dbg!(
        pattern
            .iter()
            .collect::<String>()
            .rfind("edebcaac")
            .unwrap()
    );
    dbg!((pattern.len() - x));

    println!(
        "{}",
        pattern[dbg!((billionth + start - 1..billionth + start + length - 1))]
            .iter()
            .collect::<String>()
    );
}
