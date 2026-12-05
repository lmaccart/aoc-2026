use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();

    let mut freq: HashMap<i64, i64> = HashMap::new();

    for line in input.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let n: i64 = parts[0].parse().unwrap();
        *freq.entry(n).or_insert(0) += 1;
    }
    let mut entries: Vec<(&i64, &i64)> = freq.iter().collect();

    entries.sort_by(|a, b| b.1.cmp(a.1));

    let top = &entries[..entries.len().min(3)];
    let bottom = &entries[entries.len().saturating_sub(3)..];
    let most: i64 = if top.is_empty() {
        0
    } else {
        top.iter().map(|(k, _)| **k).product()
    };
    let least: i64 = if bottom.is_empty() {
        0
    } else {
        bottom.iter().map(|(k, _)| **k).product()
    };
    
    println!("The most common three multiplied together is: {}", most);
    println!("The most common three multiplied together is: {}", least);
}
