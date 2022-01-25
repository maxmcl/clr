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
        Ok("".to_owned())
    }
}
