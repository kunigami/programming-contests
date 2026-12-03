use aoc::*;
use anyhow::{Result};
use std::collections::HashSet;

fn pos(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected {c:?}")
    }
}

fn solve(line: &str) -> Result<i32> {
    let mut r = 0;
    let mut d = 0;
    for ch in line.chars() {
        let old_r = r;
        r += 1;
        let pabs = (r / 6) * 6 + pos(ch);
        r = if pabs >= r { pabs } else { pabs + 6 };
        d += r - old_r;
    }
    return Ok(d);
}

fn solve_hard(line: &str) -> Result<i32> {
    let mut chs: Vec<char> = line.chars().collect();
 
    let score = |c| if c == 'r' { -6 } else { -pos(c) };

    chs.sort_by_key(|&c| score(c));
    let sorted: String = chs.into_iter().collect();
    solve(&sorted)
}

fn main()  -> Result<()> {
    let input = Input::new();
    let data = input.read_line()?;    
    let r = if input.is_hard() {
        solve_hard(&data)?
    } else {
        solve(&data)?
    };
    println!("{}", r);
    Ok(())
}
