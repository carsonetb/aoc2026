pub fn part1() {
    let input = include_str!("input")
        .split('\n')
        .map(|s| {
            s.chars()
                .map(|c| if c == '#' { true } else { false })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let width = input[0].len();
    let height = input.len();

    let mut squares = 0;
    for x in 0..width {
        for y in 0..height {
            let tree = input[y][x];

            if !tree {
                continue;
            }

            let mut tl = (x + 1, y);
            let mut br = (x + 1, y + 1);
            let mut bl = (x, y + 1);

            loop {
                if br.0 >= width || br.1 >= height {
                    break;
                }

                if input[tl.1][tl.0] && input[br.1][br.0] && input[bl.1][bl.0] {
                    squares += 1;
                }

                tl = (tl.0 + 1, tl.1);
                br = (br.0 + 1, br.1 + 1);
                bl = (bl.0, bl.1 + 1);
            }
        }
    }

    println!("{squares}");
}
