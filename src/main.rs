use std::{env, fs, io, process::Command};

fn main() {
    env::set_current_dir(env!("CARGO_MANIFEST_DIR")).unwrap();
    let day = env::args().nth(1).unwrap_or_else(|| {
        let mut days: Vec<String> = fs::read_dir(".").unwrap().flatten()
            .filter_map(|e| e.file_name().into_string().ok().filter(|n| n.starts_with("day")))
            .collect();
        days.sort_by_key(|d| (d.len(), d.clone()));
        println!("pick: {}", days.join(" "));
        let mut s = String::new();
        io::stdin().read_line(&mut s).unwrap();
        s
    });
    let dir = format!("day{}", day.trim().trim_start_matches("day"));
    let args = ["-O", "--edition", "2024", "main.rs", "-o", "../target/a"];
    if Command::new("rustc").args(args).current_dir(&dir).status().expect("no such day").success() {
        Command::new("../target/a").current_dir(&dir).status().unwrap();
    }
}
