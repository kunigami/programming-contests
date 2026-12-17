use aoc::*;
use anyhow::{Result};

fn find(s: &[u8], n: usize) -> bool {
    let mut pat = s[..n].to_vec();
    for i in (n..s.len()).step_by(n) {
        for j in (0..n).take_while(|&j| i + j < s.len()) {
            if s[i + j] != b'?' {
                if pat[j] == b'?' {
                    pat[j] = s[i + j];
                } else if pat[j] != s[i + j] {
                    return false;
                }
            }
        }
    }
    true
}

fn solve(s: &str) -> usize {
    (1..s.len() + 1).find(|&n| find(&s.as_bytes(), n)).unwrap()
}

fn main()  -> Result<()> {
    let mut input = Input::new()?;
    let r = if input.is_hard() {
        let s = input
            .read_lines()?
            .map(|res| Ok(res?.trim().to_owned()))
            .collect::<Result<String>>()?;
        solve(&s)
    } else {
        input
            .read_lines()?
            .map(|res| Ok(solve(res?.trim())))
            .sum::<Result<usize>>()?
    };
    println!("{}", r);
    Ok(())
}
