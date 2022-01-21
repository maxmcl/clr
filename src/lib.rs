use std::fs::File;
use std::io::prelude::*;
use std::io::BufReader;
use std::path::Path;

use clap::{App, Arg};

#[derive(Debug)]
pub struct Config {
    files: Vec<String>,
    number_lines: bool,
    number_nonblank_lines: bool,
}

#[derive(Debug)]
pub enum CatError {
    InvalidNumberOfArguments,
    FailedToReadFile,
}

struct ReadResult {
    buffer: String,
    n_lines: usize,
}

type CatResult<T> = Result<T, CatError>;

impl Config {
    pub fn from_args() -> CatResult<Self> {
        let matches = App::new("catr")
            .arg(
                Arg::new("number_lines")
                    .short('n')
                    .long("number")
                    .takes_value(false),
            )
            .arg(
                Arg::new("number_nonblank_lines")
                    .short('b')
                    .long("number-nonblank")
                    .takes_value(false),
            )
            .arg(Arg::new("files").required(true).min_values(1))
            .get_matches();
        Ok(Self {
            files: matches
                .values_of("files")
                .ok_or(CatError::InvalidNumberOfArguments)?
                .into_iter()
                .map(|s| s.to_string())
                .collect(),
            number_lines: matches.is_present("number_lines"),
            number_nonblank_lines: matches.is_present("number_nonblank_lines"),
        })
    }

    fn read_file(&self, file: &str, mut n_lines: usize) -> CatResult<ReadResult> {
        let mut buffer = String::new();
        match File::open(Path::new(&file)) {
            Ok(file) => {
                let buf_reader = BufReader::new(file);
                for line in buf_reader.lines() {
                    let line = line.map_err(|_| CatError::FailedToReadFile)?;
                    if !line.is_empty() && self.number_nonblank_lines {
                        buffer.push_str(&format!("{}\t", n_lines));
                        n_lines += 1;
                    } else if self.number_lines {
                        buffer.push_str(&format!("{}\t", n_lines));
                        n_lines += 1;
                    }
                    buffer.push_str(&line);
                    buffer.push('\n');
                }
                Ok(ReadResult { buffer, n_lines })
            }
            Err(_) => Err(CatError::FailedToReadFile),
        }
    }

    pub fn cat(&self) -> String {
        let mut buffer = String::new();
        let mut n_lines = 1;
        for file in &self.files {
            match self.read_file(&file, n_lines) {
                Ok(read_result) => {
                    n_lines += read_result.n_lines;
                    buffer.push_str(&read_result.buffer);
                }
                Err(_) => eprintln!("Failed to read file {}", file),
            }
        }
        buffer
    }
}

pub fn run() -> CatResult<()> {
    let config = Config::from_args()?;
    println!("{:#?}", config);
    println!("{}", config.cat());
    Ok(())
}
