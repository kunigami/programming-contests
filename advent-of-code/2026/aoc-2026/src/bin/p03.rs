use aoc::*;
use anyhow::{Result};

fn solve(mat: &Matrix<char>) -> i64 {
    let L = std::cmp::min(mat.nrows(), mat.ncols());
    let mut cnt = 0;
    let deltas = vec![(1, 1), (0, 1), (1, 0)];
    for i in 0..mat.nrows() {
        for j in 0..mat.ncols() {
            if mat[i][j] != '#' {
                continue;
            }
                            
            for k in 1..L {
                let valid = deltas.iter().all(|&(di, dj)| {
                    match mat.get((k * di + i) as i32, (k * dj + j) as i32) {
                        Some(c) => *c == '#',
                        None => false
                    }
                });
                if valid {
                    cnt += 1;
                }
            }
        }
    }
    cnt
}


fn solve_hard(mat: &Matrix<char>) -> i64 {
    let L = std::cmp::max(mat.nrows(), mat.ncols()) as i32;
    let mut cnt = 0;

    for i in 0..mat.nrows() {
        for j in 0..mat.ncols() {
            if mat[i][j] != '#' {
                continue;
            }

            for di in 1..L {
                for dj in 1..L {
                    let r1 = ((i as i32) + di, (j as i32) + dj);
                    let r2 = (r1.0 + dj, r1.1 - di);
                    let r3 = (r2.0 - di, r2.1 - dj);
                    let valid = vec![r1, r2, r3].iter().all(|&(i2, j2)| {
                        match mat.get(i2, j2) {
                            Some(c) => *c == '#',
                            None => false
                        }
                    });
                    if valid {
                        cnt += 1;
                    }
                }
            }
        }              
    }
    cnt + solve(mat)
}

fn main()  -> Result<()> {
    let input = Input::new();
    let data = input.read_matrix()?;    
    let r = if input.is_hard() {
        solve_hard(&data)
    } else {
        solve(&data)
    };
    println!("{}", r);
    Ok(())
}
