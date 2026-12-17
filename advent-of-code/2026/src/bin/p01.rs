use aoc::*;
use anyhow::{Result};

fn solve(mut arr: Vec<i32>, is_max: bool) -> Result<i64> {
    arr.sort();
    let mut acc = vec![];
    let mut prev = arr[0];
    let mut cnt = 1;
    for v in arr.iter() {
        if prev != *v {
            acc.push((prev, cnt));
            cnt = 1;
            prev = *v;
        } else {
            cnt += 1;
        }
    }
    acc.push((prev, cnt));
    let sign = if is_max { 1 } else { -1 };
    acc.sort_by_key(|x| sign * x.1);

    let mut r: i64 = 1;
    for i in 0..3 {
        r = r * i64::from(acc[i].0);
    }
    return Ok(r);
}

fn main()  -> Result<()> {
    let mut input = Input::new()?;
    let data = input.read_list()?;
    let r = solve(data, input.is_hard())?;
    println!("{}", r);
    Ok(())
}
