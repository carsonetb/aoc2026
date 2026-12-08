pub fn part1() {
    let seed = "fstqncjw";
    let start = 1630;
    let length = 16;

    let mut password = seed.chars().collect::<Vec<_>>();

    let mut index = 0;
    loop {
        let mut chars = password[index..=index * 2]
            .to_vec()
            .into_iter()
            .rev()
            .collect::<Vec<_>>();
        password.append(&mut chars);

        if password.len() > start + length {
            break;
        }
        index += 1;
    }

    println!(
        "{}",
        password[start - 1..start + length - 1]
            .iter()
            .collect::<String>()
    );
}
