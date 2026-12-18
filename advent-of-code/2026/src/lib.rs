#![feature(gen_blocks)]

use clap::Parser;
use std::fs::File;
use std::io::BufRead;
use std::path::PathBuf;
use anyhow::{Result, anyhow};
use std::io::BufReader;
use std::ops::{Add, Index as IndexTrait};
use std::fmt;

pub fn sub<T>(x: usize, y: usize) -> T
where 
    T: TryFrom<usize> + std::ops::Sub<Output = T>,
    T::Error: std::error::Error + Send + Sync + 'static,
{
    T::try_from(x).expect("overflow") - T::try_from(y).expect("overflow")
}

#[derive(Parser)]
struct Args {
    #[arg(long)]
    file: PathBuf,

    #[arg(long)]
    hard: bool,
}

pub struct Input {
    is_hard: bool,
    reader: BufReader<File>
}

impl Input {
    pub fn new() -> Result<Self> {
        let args = Args::parse();
        Self::from_args(&args)
    }

    fn from_args(args: &Args) -> Result<Self> {
        let file = File::open(&args.file)?;

        Ok(Self {
            is_hard: args.hard,
            reader: BufReader::new(file)
        })
    }

    pub fn is_hard(&self) -> bool {
        self.is_hard
    }

    pub fn is_done(&mut self) -> Result<bool> {
        Ok(self.reader.fill_buf()?.is_empty())
    }

    pub fn read_list(&mut self) -> Result<Vec<i32>> {
        let mut v = vec![];
        for line in (&mut self.reader).lines() {
            let line = line?;
            v.push(line.trim().parse::<i32>()?);
        }
        return Ok(v);
    }

    pub fn read_lines(&mut self) -> Result<impl Iterator<Item = Result<String>>> {
        Ok((&mut self.reader).lines().map(|line| line.map_err(Into::into)))
    }

    pub fn read_line(&mut self) -> Result<String> {
        self.read_lines()?.next().ok_or_else(|| anyhow!("unexpected EOF"))?
    }

    pub fn read_matrix(&mut self) -> Result<Matrix<char>> {
        let mut v = vec![];
        for line in (&mut self.reader).lines() {
            let line = line?;
            if line.trim() == "" {
                break;
            }
            v.push(line.chars().collect());
        }
        return Ok(Matrix::new(v));
    }
}

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Index {
    pub i: i32,
    pub j: i32,
}

impl Index {

    pub fn adj4() -> impl Iterator<Item = Index> {
        vec![(-1, 0), (0, 1), (1, 0), (0, -1)]
            .into_iter()
            .map(|(i, j)| Index{i, j})
    }
}

impl Add for Index {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            i: self.i + other.i,
            j: self.j + other.j,
        }
    }
}

impl Add<&Index> for &Index {
    type Output = Index;

    fn add(self, other: &Index) -> Index {
        Index {
            i: self.i + other.i,
            j: self.j + other.j,
        }
    }
}

#[derive(Clone)]
pub struct Matrix<T> {
    data: Vec<Vec<T>>
}

impl<T> Matrix<T> {
    pub fn new(data: Vec<Vec<T>>) -> Self {
        Self {
            data
        }
    }

    pub fn nrows(&self) -> usize {
        self.data.len()
    }

    pub fn ncols(&self) -> usize {
        self.data[0].len()
    }    

    pub fn in_range(&self, idx: &Index) -> bool {
        idx.i >= 0 && 
        idx.j >= 0 && 
        idx.i < self.nrows() as i32 && 
        idx.j < self.ncols() as i32
    }

    pub fn at(&self, idx: (usize, usize)) -> &T {
        &self.data[idx.0][idx.1]
    }

    pub fn set(&mut self, i: i32, j: i32, v: T) {
        self.data[i as usize][j as usize] = v;
    }


    pub fn get(&self, idx: &Index) -> Option<&T> {
        if self.in_range(idx) {
            return Some(&self.data[idx.i as usize][idx.j as usize]);
        }
        None
    }

    pub fn indices<'a>(&'a self) -> impl Iterator<Item = Index> + 'a {
        gen move {
            for i in 0..self.nrows() {
                for j in 0..self.ncols() {
                    yield Index{i: i as i32, j: j as i32};
                }
            }
        }
    }
}

impl<T> IndexTrait<usize> for Matrix<T> {
    type Output = Vec<T>;

    fn index(&self, i: usize) -> &Self::Output {
        &self.data[i]
    }
}

impl<T: fmt::Display> fmt::Debug for Matrix<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rows: Vec<Vec<String>> = self.data.iter()
            .map(|row| row.iter().map(ToString::to_string).collect())
            .collect();

        let width = rows.iter().flatten()
            .map(|cell| cell.chars().count())
            .max()
            .unwrap_or(0);

        for (i, row) in rows.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }

            for (j, cell) in row.iter().enumerate() {
                if j > 0 {
                    write!(f, "")?;
                }
                write!(f, "{cell:>width$}")?;
            }
        }
        Ok(())
    }
}

pub fn to_i32(s: &str) -> i32 {
    s.trim().parse::<i32>().unwrap()
}

pub fn to_i64(s: &str) -> i64 {
    s.trim().parse::<i64>().unwrap()
}


#[cfg(test)]
mod tests {
    use super::*; 
    use anyhow::{Result};

    #[test]
    fn read_lines() -> Result<()> {
        let args = Args {
            file: PathBuf::from("resources/multi-line.txt"),
            hard: false
        };
        let mut input = Input::from_args(&args)?;
        
        let mut cnt = 0;
        let exp = vec![
            "hello",
            " world",
            "foo",
            "",
            "bar"
        ];
        for line in input.read_lines().unwrap() {
            let line = line?;
            assert_eq!(line, exp[cnt]);
            cnt += 1;
        } 
        assert_eq!(cnt, 5);
        Ok(())
    }

    #[test]
    fn read_line() -> Result<()> {
        let args = Args {
            file: PathBuf::from("resources/multi-line.txt"),
            hard: false
        };
        let mut input = Input::from_args(&args)?;
        assert_eq!(input.read_line().unwrap(), "hello");
        Ok(())
    }

    #[test]
    fn read_matrices() -> Result<()> {
        let args = Args {
            file: PathBuf::from("resources/matrix.txt"),
            hard: false
        };
        let mut input = Input::from_args(&args)?;
        let mat = input.read_matrix()?;

        assert_eq!(mat.nrows(), 4);
        assert_eq!(mat.ncols(), 3);

        let mat2 = input.read_matrix()?;
        assert_eq!(mat2.nrows(), 2);
        assert_eq!(mat2.ncols(), 3);

        Ok(())
    }

    #[test]
    fn to_i32_test() {
        assert_eq!(to_i32("0"), 0);
        assert_eq!(to_i32("10"), 10);
        assert_eq!(to_i32("+123"), 123);
        assert_eq!(to_i32("-123"), -123);
    }
}

