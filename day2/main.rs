fn step1(inp: &str, colors: &[char]) {
 let mut idx = 0;
 let mut total = 0;
 for c in inp.chars() {
    let next_idx = colors.iter().position(|&listch| listch == c).unwrap() as isize;
    let change = next_idx - idx;
    idx = next_idx;
    total += if change > 0 {
        change
    } else if change == 0 {
        6
    } else {
        change + 6
    };
 }
 println!("Your total is {}.", total);
}
fn step2(inp: &str, colors: &[char]) {
    let cnt = inp.len() as isize * 6;
    let missing = colors.iter().filter(|&&c| !inp.contains(c)).count() as isize;
    println!("Total max step count is {}.", cnt + missing - 6);
}
fn main() {
    let line = std::fs::read_to_string("input.txt").unwrap();
    let inp = line.trim();
    let colors: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    step1(inp, &colors);
    step2(inp, &colors);
}
