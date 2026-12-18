use aoc::*;
use anyhow::{Result};
use std::collections::VecDeque;
use std::collections::BinaryHeap;
use std::collections::HashMap;

fn apply_dir(ps: &Vec<Index>, dir: Index, b: &Matrix<char>) -> Vec<Index> {
    ps.iter().map(|p| {
        match b.get(&(p + &dir)) {            
            Some('.') | Some('S') | Some('@') => p + &dir,
            _ => p.clone()
        }
    }).collect()
}

fn a_star(p: Vec<Index>, b: &Matrix<char>, costs: &HashMap<Index, usize>) -> usize {

    let mut distmap = HashMap::new();
    let mut q = BinaryHeap::new();
    q.push((0, 0, p.clone()));
    distmap.insert(p, 0);

    while let Some((_, dist, v)) = q.pop() {
        if *distmap.get(&v).unwrap() != dist {
            continue;
        }

        let is_end = v.iter().all(|p| b.get(p) == Some(&'S'));
        if is_end {
            return dist;
        }

        for dir in Index::adj4() {
            let nv = apply_dir(&v, dir, b);
            let ndist = dist + 1;
            if ndist < distmap.get(&nv).copied().unwrap_or(usize::MAX) {
                distmap.insert(nv.clone(), ndist);
                let lb = nv.iter().map(|p| *costs.get(p).unwrap()).max().unwrap();
                q.push((-((ndist + lb) as i32), dist + 1, nv))
            }
        }
    }    
    panic!("unexpected")
}


fn bfs(b: &Matrix<char>) -> HashMap<Index, usize> {
    let mut q = VecDeque::new();
    for idx in b.indices() {
        if b.get(&idx) == Some(&'S') {
            q.push_back((idx, 0));
        }
    }

    let mut costs = HashMap::new();
    while let Some((v, cost)) = q.pop_front() {        
        costs.insert(v.clone(), cost);

        for dir in Index::adj4() {
            let u = &v + &dir;
            if !costs.contains_key(&u) {
                match b.get(&u) {
                    Some('.') | Some('@') => {
                        q.push_back((u, cost + 1));
                    }
                    _ => {}
                }
            }
        }
    }
    costs
}


fn main() -> Result<()> {

    let mut input = Input::new()?;

    let mut t = 1;
    while !input.is_done()? {
        let mat = input.read_matrix()?;
        println!("{:?}", mat); 

        let costs = bfs(&mat);
        let ini = mat.indices().filter(|idx| mat.get(&idx) == Some(&'@')).collect();

        let cost = if input.is_hard() {
            a_star(ini, &mat, &costs)
        } else {
            ini.iter().map(|p| costs.get(p).unwrap()).sum()
        };
        t *= cost;
    }
    println!("{t}");

    Ok(())
}