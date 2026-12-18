use aoc::*;
use anyhow::{Result};
use regex::Regex;
use std::cmp::Reverse;

#[derive(Debug)]
enum Identifier {
    Var, 
    Lit(i64)
}

#[derive(Debug)]
struct Stmt {
    expr: (Identifier, char, Identifier),
    cond: (char, i64)
}

type Interval = (i64, i64, i64);

fn parse_id(s: &str) -> Identifier {
    if s == "acc" { Identifier::Var } else { Identifier::Lit(to_i64(s)) }
}

fn parse(s: &str) -> Result<Stmt> {
    let to_char = |s: &str| s.chars().next().unwrap();
    let parts: Vec<&str> = s.split("if").collect();

    let re = Regex::new(r"(\-?[a-z0-9]+) ([\+\-]) (\-?[a-z0-9]+)")?;
    let g = re.captures(parts[0]).expect("expr should be in this format."); 
    let expr = (parse_id(&g[1]), to_char(&g[2]), parse_id(&g[3]));

    let cond = if parts.len() == 2 {
        let re = Regex::new(r"acc ([<>]) (\-?[a-z0-9]+)")?;
        let g = re.captures(parts[1]).expect("cond should be in this format."); 
        (to_char(&g[1]), to_i64(&g[2]))
    } else {
        ('<', i64::MAX) // tautology
    };

    Ok(Stmt {expr, cond})
}

fn get_val(id: &Identifier, acc: i64) -> i64 {
    match id {
        Identifier::Var => acc, 
        Identifier::Lit(x) => *x,
    }
}

fn eval_expr(x: i64, (lhs, op, rhs): &(Identifier, char, Identifier)) -> i64 {
    let lhs = get_val(&lhs, x);
    let rhs = get_val(&rhs, x);
    if *op == '+' { lhs + rhs } else { lhs - rhs }
}

fn eval(acc: i64, &Stmt {cond: (op, lit), ref expr}: &Stmt) -> i64 {
    let pass = if op == '<' { acc < lit } else { acc > lit };
    if pass { eval_expr(acc, expr) } else { acc }
}

fn eval_inter(&(l, u, c): &Interval, expr: &(Identifier, char, Identifier)) -> Interval {
    let lv = eval_expr(l, expr);
    let uv = eval_expr(u, expr);
    if uv < lv { (uv, lv, c) } else { (lv, uv, c) }
}

fn dedup_inters(ints: &Vec<Interval>) -> Vec<Interval> {
    let mut dedupd = vec![];
    let mut cnt = ints[0].2;
    for i in 1..ints.len() {
        if (ints[i-1].0, ints[i-1].1) != (ints[i].0, ints[i].1) {
            dedupd.push((ints[i-1].0, ints[i-1].1, cnt));            
            cnt = 0;
        } 
        cnt += ints[i].2;        
    }
    dedupd.push((ints[ints.len()-1].0, ints[ints.len()-1].1, cnt));
    dedupd
}

fn eval_intervals(inters: &Vec<Interval>, stmt: &Stmt) -> Vec<Interval> {
    let mut new_inters = vec![];
    let expr = &stmt.expr;
    let (op, lit) = stmt.cond.clone();
    for inter in inters {
        let (l, u, c) = inter.clone();
        if op == '<' {
            if lit <= l { // unaffected
                new_inters.push(inter.clone());
            } else if u < lit { // completely affected
                new_inters.push(eval_inter(inter, expr));        
            } else { // split
                new_inters.push(eval_inter(&(l, lit - 1, c), expr));
                new_inters.push((lit, u, c));
            }
        } else {
            if lit >= u { // unaffected
                new_inters.push(inter.clone());
            } else if l > lit { // completely affected
                new_inters.push(eval_inter(inter, expr));        
            } else { // split
                new_inters.push((l, lit, c));
                new_inters.push(eval_inter(&(lit + 1, u, c), expr));
            }
        }
    }

    new_inters.sort_by_key(|&(f, s, c)| (f, Reverse(s), c));
    dedup_inters(&new_inters)
}

fn main() -> Result<()> {

    let mut input = Input::new()?;
    let is_hard = input.is_hard();
    let stmts = input.read_lines()?.map(|line| {
        parse(&line.unwrap()).expect("parses correctly")
    });

    let t = if is_hard {
        let inters = vec![(i64::MIN / 2, i64::MAX / 2, 1)];
        stmts
            .fold(inters, |inters, stmt| eval_intervals(&inters, &stmt))
            .into_iter()
            .filter(|inter| inter.0 <= 2026 && inter.1 >= 2026)
            .map(|inter| inter.2)
            .sum::<i64>()
    } else {
        stmts.fold(2026, |acc, stmt| eval(acc, &stmt))     
    };
    println!("{t}");
    Ok(())
}