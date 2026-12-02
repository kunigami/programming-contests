
use clap::Parser;
use std::fs::File;
use std::io::BufRead;
use std::path::PathBuf;
use anyhow::{Result};
use std::io::BufReader;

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

    pub fn read_list(&self) -> Result<Vec<i32>> {
        let file = File::open(&self.args.file)?;
        let reader = BufReader::new(file);

        let mut v = vec![];
        for line in reader.lines() {
            let line = line?;
            v.push(line.trim().parse::<i32>()?);
        }
        return Ok(v);
    }
}
