use aoc::*;
use anyhow::{Result};

fn solve(mat: &Matrix<char>) -> i64 {
    let m = std::cmp::min(mat.nrows(), mat.ncols());
    let mut cnt = 0;
    for (i, j) in mat.indices().filter(|&idx| *mat.at(idx) == '#') {                            
        for k in 1..m {
            let is_all = vec![(i + k, j + k), (i, j + k), (i + k, j)]
                .into_iter()
                .all(|(i, j)| mat.get(i as i32, j as i32) == Some(&'#'));
            if is_all {
                cnt += 1;
            }
        }
    }
    cnt
}

fn solve_hard(mat: &Matrix<char>) -> i64 {
    let indices: Vec<_> = mat
        .indices()
        .filter(|&idx| *mat.at(idx) == '#').collect();
    let mut cnt = 0;

    for &(i, j) in indices.iter() {
        for &(i2, j2) in indices.iter() {
            if i2 > i && j2 > j {
                let d = ((i2 - i) as i32, (j2 - j) as i32);
                let r1 = (i2 as i32, j2 as i32);
                let r2 = (r1.0 + d.1, r1.1 - d.0);
                let r3 = (r2.0 - d.0, r2.1 - d.1);
                let is_all = vec![r1, r2, r3]
                    .into_iter()
                    .all(|(i, j)| mat.get(i, j) == Some(&'#'));
                if is_all {
                    cnt += 1;
                }
            }
        }
    }
    cnt + solve(mat)
}

fn main()  -> Result<()> {
    let mut input = Input::new()?;
    let data = input.read_matrix()?;    
    let r = if input.is_hard() {
        solve_hard(&data)
    } else {
        solve(&data)
    };
    println!("{}", r);
    Ok(())
}
