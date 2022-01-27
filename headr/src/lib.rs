use std::fs::File;
use std::io::{self, stdin, BufRead, BufReader};
use std::path::Path;

use clap::{App, Arg};

type HeadResult<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Debug)]
pub struct Config {
    files: Vec<String>,
    n_lines: Option<usize>,
    n_bytes: Option<usize>,
}

impl Config {
    pub fn get_args() -> HeadResult<Config> {
        let matches = App::new("headr")
            .arg(
                Arg::new("n_lines")
                    .short('n')
                    .long("lines")
                    .takes_value(true),
            )
            .arg(
                Arg::new("n_bytes")
                    .short('c')
                    .long("bytes")
                    .takes_value(true),
            )
            .arg(Arg::new("files").default_value("-").min_values(1))
            .get_matches();
        let mut n_lines = matches
            .value_of("n_lines")
            .and_then(|n| n.parse::<usize>().ok());
        let n_bytes = matches
            .value_of("n_bytes")
            .and_then(|n| n.parse::<usize>().ok());
        if n_lines.is_none() && n_bytes.is_none() {
            n_lines = Some(10)
        }
        Ok(Self {
            files: matches
                .values_of("files")
                .unwrap()
                .map(|val| val.into())
                .collect(),
            n_lines,
            n_bytes,
        })
    }

    pub fn head(&self) -> HeadResult<String> {
        match self.files[0].as_ref() {
            "-" => {
                // Read from stdin
                let mut reader = BufReader::new(stdin());
                self.read_file(&mut reader)
            }
            _ => match self.files.len() {
                1 => {
                    let mut reader = BufReader::new(File::open(Path::new(&self.files[0]))?);
                    Ok(self.read_file(&mut reader)?)
                }
                _ => {
                    let mut buffer = String::new();
                    for file in &self.files {
                        buffer.push_str(&Self::make_banner(file));
                        let mut reader = BufReader::new(File::open(Path::new(&file))?);
                        buffer.push_str(&self.read_file(&mut reader)?);
                        buffer.push_str("\n\n");
                    }
                    buffer.pop();
                    Ok(buffer)
                }
            },
        }
    }

    pub fn make_banner(file: &str) -> String {
        format!("==> {} <==\n", file)
    }

    fn read_file(&self, reader: &mut dyn BufRead) -> HeadResult<String> {
        if let Some(n_lines) = self.n_lines {
            // Return top n lines
            Ok(reader
                .lines()
                .take(n_lines)
                .collect::<io::Result<Vec<String>>>()?
                .join("\n"))
        } else if let Some(n_bytes) = self.n_bytes {
            // Return top n bytes
            let mut buffer = vec![0u8; n_bytes];
            // NOTE: can't use .take() because of trait object
            let mut idx = 0;
            loop {
                match reader.read(&mut buffer[idx..])? {
                    0 => break,
                    n => idx = n,
                }
            }
            println!("{:?}", buffer);
            Ok(String::from_utf8(buffer)?)
        } else {
            unreachable!();
        }
    }
}
