use clap::Parser;
use regex::{Regex, RegexBuilder};
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Config {
    
    query: String,

    #[arg(required = false)]
    files: Vec<String>,

    #[arg(short = 'i', long)]
    ignore_case: bool,

    #[arg(short = 'v', long)]
    invert_match: bool,

    #[arg(short = 'n', long)]
    line_number: bool,

    #[arg(short = 'l', long)]
    files_with_matches: bool,

    #[arg(short = 'c', long)]
    count: bool,
}

fn main() {
    let config = Config::parse();

    if let Err(e) = run(&config) {
        eprintln!("Помилка виконання: {}", e);
        std::process::exit(1);
    }
}

fn run(config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    
    let regex = RegexBuilder::new(&config.query)
        .case_insensitive(config.ignore_case) // Врахування флагу -i
        .build()?;


    if config.files.is_empty() {
        let stdin = io::stdin();
        let reader = stdin.lock();
        process_stream(reader, config, &regex, None)?;
    } else {
        for filename in &config.files {
            match File::open(filename) {
                Ok(file) => {
                    let reader = BufReader::new(file);
                    process_stream(reader, config, &regex, Some(filename))?;
                }
                Err(e) => {
                    eprintln!("Помилка читання файлу {}: {}", filename, e);
                }
            }
        }
    }

    Ok(())
}

fn process_stream<R: BufRead>(
    reader: R,
    config: &Config,
    regex: &Regex,
    filename: Option<&String>,
) -> Result<(), io::Error> {
    let mut match_count = 0;
    let mut file_has_match = false;

    for (line_num, line_result) in reader.lines().enumerate() {
        let line = line_result?;
        let current_line_num = line_num + 1;

        let is_match = regex.is_match(&line);
        
        let should_output = if config.invert_match {
            !is_match
        } else {
            is_match
        };

        if should_output {
            match_count += 1;
            file_has_match = true;

            if !config.count && !config.files_with_matches {

                let mut output = String::new();

                if config.files.len() > 1 && filename.is_some() {
                    output.push_str(filename.unwrap());
                    output.push(':');
                }

                if config.line_number {
                    output.push_str(&format!("{}:", current_line_num));
                }

                output.push_str(&line);
                println!("{}", output);
            }
        }
    }

    if config.count {
        if let Some(name) = filename {
            print!("{}:", name);
        }
        println!("{}", match_count);
    } else if config.files_with_matches && file_has_match {
        if let Some(name) = filename {
            println!("{}", name);
        }
    }

    Ok(())
}