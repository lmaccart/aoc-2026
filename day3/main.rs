fn main() {
    let inp = std::fs::read_to_string("input.txt").unwrap();
    let forest: Vec<Vec<char>> = inp
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();
    let rows = forest.len();
    let cols = forest[0].len();
    let mut count: i32 = 0;
    for i in 0..rows {
        for j in 0..cols {
            if forest[i][j] == '#' {
                if i > j {
                    for k in 1..(rows - j) {
                        count += check_n(k, &forest, i, j, rows, cols);
                    }
                    continue;
                }
                for k in 1..(cols - i) {
                    count += check_n(k, &forest, i, j, rows, cols);
                }
            }
        }
    }
    println!("Total count was {}.", count);
}
fn check_n(n: usize, forest: &[Vec<char>], i: usize, j: usize, rows: usize, cols: usize) -> i32 {
    if i+n < rows && j+n < cols && 
        forest[i+n][j+n] == '#' && forest[i+n][j] == '#' && 
        forest[i][j+n] == '#' {
            return 1;
        }
    else {
        return 0;
    }
}
