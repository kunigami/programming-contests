#![feature(gen_blocks)]

use clap::Parser;
use std::fs::File;
use std::io::BufRead;
use std::path::PathBuf;
use anyhow::{Result};
use std::io::BufReader;
use std::ops::{Index, IndexMut};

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
    args: Args 
}

impl Input {
    pub fn new() -> Self {
        Self {
            args: Args::parse(),
        }
    }

    pub fn is_hard(&self) -> bool {
        self.args.hard
    }

    fn read_file(&self) -> Result<BufReader<File>> {
        let file = File::open(&self.args.file)?;
        Ok(BufReader::new(file))
    }

    pub fn read_list(&self) -> Result<Vec<i32>> {
        let reader = self.read_file()?;

        let mut v = vec![];
        for line in reader.lines() {
            let line = line?;
            v.push(line.trim().parse::<i32>()?);
        }
        return Ok(v);
    }

    pub fn read_line(&self) -> Result<String> {
        let mut reader = self.read_file()?;
        let mut line = String::new();
        reader.read_line(&mut line)?;
        return Ok(line.trim().to_owned());
    }

    pub fn read_matrix(&self) -> Result<Matrix<char>> {
        let mut reader = self.read_file()?;
        let mut v = vec![];
        for line in reader.lines() {
            v.push(line?.chars().collect());
        }
        return Ok(Matrix::new(v));
    }
}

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

    pub fn in_range(&self, i: i32, j: i32) -> bool {
        i >= 0 && j >= 0 && i < self.nrows() as i32 && j < self.ncols() as i32
    }

    pub fn at(&self, idx: (usize, usize)) -> &T {
        &self.data[idx.0][idx.1]
    }


    pub fn get(&self, i: i32, j: i32) -> Option<&T> {
        if self.in_range(i, j) {
            return Some(&self.data[i as usize][j as usize]);
        }
        None
    }

    pub fn indices<'a>(&'a self) -> impl Iterator<Item = (usize, usize)> + 'a {
        gen move {
            for i in 0..self.nrows() {
                for j in 0..self.ncols() {
                    yield (i, j);
                }
            }
        }
    }
}

impl<T> Index<usize> for Matrix<T> {
    type Output = Vec<T>;

    fn index(&self, i: usize) -> &Self::Output {
        &self.data[i]
    }
}
