use aoc::*;
use anyhow::{Result};

fn solve(s: &str, p: i64) -> char {
    if (p as usize) < s.len() {
        return s.chars().nth(p as usize).unwrap();
    }
    let x = p - (s.len() as i64);
    let g = ((8 * x + 1).isqrt() - 1) / 2;
    let off = x - g * (g + 1) / 2;
    solve(s, 2*g - off)
}

fn solven(s: &str, p: i64, len: i64) -> String {
    (0..len).map(|i| solve(s, p + i)).collect()
}

fn main()  -> Result<()> {
    let mut input = Input::new()?;
    let lines = input.read_lines()?.collect::<Result<Vec<_>>>()?;

    let seed = lines[0].split_once(':').unwrap().1.trim();
    let mut start = to_i64(lines[1].split_once(':').unwrap().1);
    let len = to_i64(lines[2].split_once(':').unwrap().1);

    if input.is_hard() {
        start += 100000000000000;
    }
    let r = solven(&seed, start - 1, len);
    println!("{r}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*; 

    #[test]
    fn test_example1() -> Result<()> {
        let exp = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        for i in 0..exp.len() {
            assert_eq!(solve("abcde", i as i64), exp.chars().nth(i).unwrap(), "Failed for i={i}");
        }
        assert_eq!(solven("abcde", 60 - 1, 8), "dceacbed");
        Ok(())
    }

    #[test]
    fn test_example2() -> Result<()> {
        assert_eq!(solven("abcde", 100000000000060 - 1, 8), "edebcaac");
        Ok(())
    }
}
