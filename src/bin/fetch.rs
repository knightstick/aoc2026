use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
    str::FromStr,
};

#[derive(Debug, PartialEq)]
struct Puzzle {
    year: u32,
    day: u32,
}

#[derive(Debug, PartialEq)]
struct ParseError;

const DEFAULT_YY: u32 = 26;

impl FromStr for Puzzle {
    type Err = ParseError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let (year, rest) = match name.strip_prefix("y") {
            Some(after_y) => {
                let (digits, rest) = after_y.split_at_checked(2).ok_or(ParseError)?;
                let year = digits.parse().map_err(|_| ParseError)?;

                (year, rest)
            }
            None => (DEFAULT_YY, name),
        };

        let after_day = rest
            .strip_prefix("day")
            .or_else(|| rest.strip_prefix("d"))
            .ok_or(ParseError)?;

        let day = after_day.parse().map_err(|_| ParseError)?;

        Ok(Puzzle {
            year: 2000 + year,
            day,
        })
    }
}

fn main() {
    let Ok(_) = dotenvy::dotenv() else {
        exit_fail("No .env file found")
    };

    let args: Vec<String> = std::env::args().skip(1).collect();

    let [name] = args.as_slice() else {
        exit_fail("usage: fetch <name>")
    };

    if let Err(e) = fetch(name) {
        exit_fail(&e.to_string())
    }
}

#[derive(Debug)]
enum FetchError {
    InvalidName(String),
    MissingVar(&'static str),
    Request(ureq::Error),
    Save(PathBuf, io::Error),
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FetchError::InvalidName(name) => {
                write!(f, "invalid puzzle name {name:?}")
            }
            FetchError::MissingVar(var) => write!(f, "missing env var: {var}"),
            FetchError::Request(ureq::Error::StatusCode(400)) => {
                write!(f, "request rejected")
            }
            FetchError::Request(ureq::Error::StatusCode(404)) => {
                write!(f, "puzzle not found")
            }
            FetchError::Request(err) => write!(f, "request failed: {err}"),
            FetchError::Save(path, err) => write!(f, "can't save {}: {err}", path.display()),
        }
    }
}

impl std::error::Error for FetchError {}

impl From<ureq::Error> for FetchError {
    fn from(err: ureq::Error) -> Self {
        FetchError::Request(err)
    }
}

fn fetch(name: &str) -> Result<(), FetchError> {
    let puzzle: Puzzle = name
        .parse()
        .map_err(|_| FetchError::InvalidName(name.to_string()))?;

    let output_path = build_output_path(name);

    if output_path.exists() {
        println!("already have {}", output_path.display());
        return Ok(());
    }

    let url = build_url(puzzle);
    let session = env_var("AOC_SESSION")?;

    let data = http_get(&url, session.trim())?;

    save(&data, &output_path)?;
    println!("saved {} bytes to {}", data.len(), output_path.display());

    Ok(())
}

fn env_var(key: &'static str) -> Result<String, FetchError> {
    std::env::var(key).map_err(|_| FetchError::MissingVar(key))
}

fn save(data: &str, path: &Path) -> Result<(), FetchError> {
    let fail = |err| FetchError::Save(path.to_path_buf(), err);

    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(fail)?;
    }
    fs::write(path, data).map_err(fail)
}

fn http_get(url: &str, session: &str) -> Result<String, ureq::Error> {
    let body = ureq::get(url)
        .header("Cookie", format!("session={session}"))
        .header(
            "User-Agent",
            "github.com/knightstick/aoc2026 by chrisjohnjewell@gmail.com",
        )
        .call()?
        .body_mut()
        .read_to_string()?;

    Ok(body)
}

fn build_url(Puzzle { year, day }: Puzzle) -> String {
    format!("https://adventofcode.com/{year}/day/{day}/input")
}

fn build_output_path(name: &str) -> PathBuf {
    Path::new("data").join(format!("{name}.txt"))
}

fn exit_fail(reason: &str) -> ! {
    eprintln!("{reason}");
    std::process::exit(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_puzzle() {
        let cases = [
            ("y25d02", Ok(Puzzle { year: 2025, day: 2 })),
            ("day01", Ok(Puzzle { year: 2026, day: 1 })),
            (
                "day11",
                Ok(Puzzle {
                    year: 2026,
                    day: 11,
                }),
            ),
            ("dayxx", Err(ParseError)),
            ("fetch", Err(ParseError)),
            ("y2", Err(ParseError)),
        ];

        for (name, expected) in cases {
            assert_eq!(name.parse(), expected, "name: {name}")
        }
    }

    #[test]
    fn test_request_errors_explain_the_status() {
        let cases = [
            (400, "request rejected"),
            (404, "puzzle not found"),
            (500, "request failed: http status: 500"),
        ];

        for (status, expected) in cases {
            let error = FetchError::Request(ureq::Error::StatusCode(status));
            assert_eq!(error.to_string(), expected, "status: {status}")
        }
    }

    #[test]
    fn test_save_reports_the_path_it_could_not_write() {
        let blocker = std::env::temp_dir().join(format!("fetch-test-{}", std::process::id()));
        fs::write(&blocker, "a file where a directory is needed").unwrap();
        let path = blocker.join("input.txt");

        let error = save("data", &path).unwrap_err();

        fs::remove_file(&blocker).unwrap();
        assert!(matches!(error, FetchError::Save(ref failed, _) if *failed == path));
    }
}
