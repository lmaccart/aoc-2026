fn star1() {
    let inp = std::fs::read_to_string("input.txt").unwrap();
    let mut tot = 0;
    for line in inp.lines() {
        let len = line.len();
        let chars: Vec<char> = line.chars().collect();
        let mut size = len;
        for i in 1..len {
            let mut pattern = vec!['?'; i];
            let mut is_match = true;
            for (j, &c) in chars.iter().enumerate() {
                if c == '?' {
                    continue;
                }
                let slot = &mut pattern[j % i];
                if *slot == '?' {
                    *slot = c;
                } else if *slot != c {
                    is_match = false;
                    break;
                }
            }
            if is_match {
                size = i;
                break;
            }
        }
        tot += size;
    }
    println!("The total count was {}.", tot);
}
fn star2() {
    let mut tot = 0;
    let inp: String = std::fs::read_to_string("input.txt").unwrap().split_whitespace().collect();
    let len = inp.len();
    let chars: Vec<char> = inp.chars().collect();
    let mut size = len;
    for i in 1..len {
        let mut pattern = vec!['?'; i];
        let mut is_match = true;
        for (j, &c) in chars.iter().enumerate() {
            if c == '?' {
                continue;
            }
            let slot = &mut pattern[j % i];
            if *slot == '?' {
                *slot = c;
            } else if *slot != c {
                is_match = false;
                break;
            }
        }
        if is_match {
            size = i;
            break;
        }
    }
    tot += size;
    println!("The count of the collapsed string was {}.", tot);
}
fn main() {
    star1();
    star2();
}
