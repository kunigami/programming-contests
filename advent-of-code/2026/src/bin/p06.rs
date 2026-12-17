use aoc::*;
use anyhow::{Result};
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use maplit::hashmap;

fn circ(v: &(i32, i32), r: i32) -> HashSet<(i32, i32)> {
    let mut pts = HashSet::new();
    let mut s = (v.0, v.1 + r);
    pts.insert(s);
    let deltas = vec![(1, -1), (-1, -1), (-1, 1), (1, 1)];
    for d in deltas {
        for i in 0..r {
            s = (s.0 + d.0, s.1 + d.1);
            pts.insert(s);
        }
    }
    return pts;
}

fn draw(mat: &Vec<Vec<char>>) {
    for i in 0..mat.len() {
        let mut line = "".to_owned();
        for j in 0..mat[0].len() {
            line.push(mat[i][j]);
        }
        println!("{line}");
    }
}

fn bfs(v: i32, e: &HashMap<i32, Vec<i32>>, max_d: i32) -> HashSet<i32> {
    let mut q = VecDeque::new();
    let mut bord = HashSet::new();
    let mut seen = HashSet::new();
    q.push_back((v, 0));
    while let Some((v, d)) = q.pop_front() {
        if seen.contains(&v) {
            continue;
        }
        seen.insert(v);
        if d == max_d {
            bord.insert(v);
        } else {
            for &dst in &e[&v] {
                q.push_back((dst, d + 1));
            }
        }
    }
    return bord;
}

fn shortest(s: i32, t: i32, e: &HashMap<i32, Vec<i32>>) -> i32 {
    let mut q = VecDeque::new();
    let mut seen = HashSet::new();
    q.push_back((s, 0));
    while let Some((v, d)) = q.pop_front() {
        if v == t {
            return d;
        }
        if seen.contains(&v) {
            continue;
        }
        seen.insert(v);
        for &dst in &e[&v] {
            q.push_back((dst, d + 1));
        }        
    }
    return -1;
}

fn positions(x: i32, pos: &HashMap<i32, (i32, i32)>, e: &HashMap<i32, Vec<i32>>) -> HashSet<(i32, i32)> {
    let mut inter = HashSet::new();
     for (i, (&id, pts)) in pos.iter().enumerate() {
        let d = shortest(id, x, &e);
        let bord = circ(&pts, d);
        if inter.len() == 0 {
            inter = bord;
        } else {
            inter = inter.intersection(&bord).copied().collect();
        }        
    }
    return inter;
}

fn main()  -> Result<()> {
    let mut input = Input::new()?;
    let mut e: HashMap<i32, Vec<i32>> = HashMap::new();

    for line in input.read_lines()? {
        let line = line?;
        let (src, dsts) = line.split_once('-').expect("missing delimiter");
        let src = to_i32(src);
        for dst in dsts.split(',') {
            let dst = to_i32(dst);
            e.entry(src).or_default().push(dst);
            e.entry(dst).or_default().push(src);
        }
    }

    let n = e.len() as i32;
    let side = n.isqrt();
    println!("{}", side);

    if input.is_hard() {
        // (only works for the large instance)

        let N = 100;
        let mut mat = (0..N).map(|_| vec!['.'; N]).collect::<Vec<Vec<char>>>();

        // inspection: ids with 2 neighbors
        let mut sym: HashMap<i32, char> = hashmap!{
            1502 => 'a',
            1321 => 'b',
            999 => 'c',
            400 => 'd',
        };

        let pos = hashmap!{1 => (47, 30), 2 => (29, 59), 3 => (56, 35)};
        let mut candidates = hashmap!{};
        for (src, dsts) in &e {
            if dsts.len() == 2 {
                let ps = positions(*src, &pos, &e);    
                for &p in &ps {                    
                    mat[(p.0 - 1) as usize][(p.1 - 1) as usize] = sym[src];                
                }
                candidates.insert(src, ps);
            }
        }
        // From visual inspection:
        //
        // top-left: 1502
        // top-right 1321
        // bottom-left: 999
        // bottom-right: 400

        for &(i1, j1) in &candidates[&1502] {
            for &(i2, j2) in &candidates[&1321] {
                if i1 == i2 && j2 - j1 + 1 == side {
                    // Found single match: (20, 26), (20, 66)
                    println!("TL: ({i1}, {j1}), TR: ({i2}, {j2})");
                }
            }
        }
        // Size is 40. Hence bottom are (60, 26), (60, 66)

        let pos = hashmap!{
            1502 => (20, 26), 
            1321 => (20, 66), 
            999 => (60, 26), 
            400 => (60, 66)
        };
        let inter = positions(2026, &pos, &e);
        for p in &inter {
            mat[p.0 as usize][p.1 as usize] = 'O';
        }
        println!("answer: {:?}", inter);

        draw(&mat);

    } else {
        let dist = side - 1;

        let mut inter = HashSet::new();
        for (src, dsts) in &e {
            if dsts.len() == 2 {
                let bord = bfs(*src, &e, dist);
                if inter.len() == 0 {
                    inter = bord;
                } else {
                    inter = inter.intersection(&bord).copied().collect();
                }
            }
        }
        println!("{:?}", inter);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*; 

    #[test]
    fn test_circ() -> Result<()> {
        let pts = circ(&(3, 3), 2);  
        let exp = vec![
            (3, 5), (4, 4), (5, 3), (4, 2), (3, 1), (2, 2), (1, 3), (2, 4)
        ];
        let exp: HashSet<_> = exp.into_iter().collect();
        assert_eq!(pts, exp);
        Ok(())
    }

}