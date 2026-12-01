use std::collections::HashMap;

pub fn part1() {
    let input = include_str!("input");
    let mut count = HashMap::new();
    for number in input
        .split("\n")
        .map(|num| u32::from_str_radix(num, 10).unwrap())
    {
        if let Some(count) = count.get_mut(&number) {
            *count += 1;
        } else {
            count.insert(number, 1);
        }
    }
    let mut sorted = count.iter().collect::<Vec<_>>();
    sorted.sort_by(|(_, left), (_, right)| left.cmp(right));
    sorted.reverse();

    println!("{}", sorted[0].0 * sorted[1].0 * sorted[2].0);
}
