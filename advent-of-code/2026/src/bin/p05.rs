use aoc::*;
use anyhow::{Result};
use regex::Regex;
use std::collections::HashSet;
use std::collections::VecDeque;

#[derive(Debug, PartialEq)]
enum Op {
    App(char),
    Mul(i32),
    Div(i32),
    Repl(char, char),
    Oct, 
    Bksp,
}

fn to_i32(s: &str) -> i32 {
    s.parse::<i32>().unwrap()
}

fn apply(x: i32, op: &Op) -> i32 {
    match &op {
        Op::App(c) => {
            let mut s = x.to_string();
            s.push(*c);
            to_i32(&s)
        }
        Op::Mul(n) => x * n, 
        Op::Div(n) => x / n, 
        Op::Repl(src, dest) => {
            to_i32(&x.to_string().replace(*src, &dest.to_string()))
        }
        Op::Oct => to_i32(&format!("{x:o}")),
        Op::Bksp => x / 10
    }
}

fn parse(s: &str) -> Result<Op> {
    let re = Regex::new(r"([0-9]+)\->([0-9]+)")?;
    let to_char = |s: &str| s.chars().next().unwrap();
    let op = match s {
        "oct" => Op::Oct,
        "bksp" => Op::Bksp,
        s if s.starts_with('/') => Op::Div(to_i32(&s[1..])),
        s if s.starts_with('*') => Op::Mul(to_i32(&s[1..])),
        _ if let Some(g) = re.captures(s) => {
            Op::Repl(to_char(&g[1]), to_char(&g[2]))
        },
        _ => Op::App(to_char(s))        
    };
    Ok(op)
}

fn solve(ops: &[Op], max_depth: usize) -> i32 {    
    let mut seen = HashSet::new();
    let mut q = VecDeque::new();
    q.push_back((0, 0));
    while let Some((v, d)) = q.pop_front() {
        if d <= max_depth && v < 10000 && !seen.contains(&v) {
            seen.insert(v);
            for op in ops.iter() {
                q.push_back((apply(v, &op), d + 1));
            }
        }
    }
    seen.iter().sum()
}

fn main()  -> Result<()> {
    let input = Input::new();
    let ops = input.read_line()?
        .split_whitespace()
        .map(|s| parse(&s[1..s.len()-1]))
        .collect::<Result<Vec<_>>>()?;
    let max_depth = if input.is_hard() { 3 } else { 10000 };
    let t = solve(&ops, max_depth);
    println!("{}", t);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*; 

    #[test]
    fn test_parse() -> Result<()> {
        let op = parse("1->9")?;    
        assert_eq!(op, Op::Repl('1', '9'));
        Ok(())
    }

    #[test]
    fn app() -> Result<()> {
        let op = Op::App('9');
        assert_eq!(apply(0, &op), 9);
        assert_eq!(apply(1, &op), 19);
        Ok(())
    }

    #[test]
    fn mul() -> Result<()> {
        let op = Op::Mul(9);
        assert_eq!(apply(0, &op), 0);
        assert_eq!(apply(1, &op), 9);
        assert_eq!(apply(9, &op), 81);
        Ok(())
    }

    #[test]
    fn div() -> Result<()> {
        let op = Op::Div(2);
        assert_eq!(apply(0, &op), 0);
        assert_eq!(apply(2, &op), 1);
        assert_eq!(apply(9, &op), 4);
        Ok(())
    }

    #[test]
    fn repl() -> Result<()> {
        let op = Op::Repl('1', '9');
        assert_eq!(apply(0, &op), 0);
        assert_eq!(apply(1, &op), 9);
        assert_eq!(apply(121, &op), 929);
        assert_eq!(apply(81, &op), 89);
        Ok(())
    }

    #[test]
    fn oct() -> Result<()> {
        let op = Op::Oct;
        assert_eq!(apply(0, &op), 0);
        assert_eq!(apply(8, &op), 10);
        assert_eq!(apply(10, &op), 12);
        assert_eq!(apply(123, &op), 173);
        Ok(())
    }

    #[test]
    fn bksp() -> Result<()> {
        let op = Op::Bksp;
        assert_eq!(apply(0, &op), 0);
        assert_eq!(apply(1, &op), 0);
        assert_eq!(apply(123, &op), 12);
        Ok(())
    }
}

