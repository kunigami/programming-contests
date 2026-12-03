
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
}
