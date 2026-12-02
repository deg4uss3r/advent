use std::{collections::HashMap, fmt, fs::File, io::prelude::*};

use anyhow::Context;
use clap::{Arg, Command};

fn read_input_file(input_path: &str) -> Result<String, anyhow::Error> {
    let mut file =
        File::open(input_path).context(format!("Error opening input file '{}'", input_path))?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .context(format!("Error reading file '{}'", input_path))?;
    Ok(contents)
}

fn parse_input(input: &str) -> Result<HashMap<u32, u32>, anyhow::Error> {
    let ids: Vec<u32> = input
        .lines()
        .map(|line| line.parse::<u32>().unwrap())
        .collect();

    let mut id_counts: HashMap<u32, u32> = HashMap::new();

    for id in ids {
        *id_counts.entry(id).or_insert(0) += 1;
    }

    Ok(id_counts)
}

fn part_1(ids: HashMap<u32, u32>) -> Result<u32, anyhow::Error> {
    let mut id_counts_sort = ids.iter().collect::<Vec<(&u32, &u32)>>();

    id_counts_sort.sort_unstable_by(|a, b| b.1.cmp(a.1));

    let mut sums = 1;

    id_counts_sort[0..3]
        .iter()
        .for_each(|(id, _counts)| sums *= *id);

    Ok(sums)
}

fn part_2(ids: HashMap<u32, u32>) -> Result<u32, anyhow::Error> {
    let mut id_counts_sort = ids.iter().collect::<Vec<(&u32, &u32)>>();

    id_counts_sort.sort_unstable_by(|a, b| a.1.cmp(b.1));

    let mut sums = 1;

    id_counts_sort[0..3]
        .iter()
        .for_each(|(id, _counts)| sums *= *id);

    Ok(sums)
}

fn main() -> Result<(), anyhow::Error> {
    let matches = Command::new("AoC 2026: day_1")
        .version("1.0")
        .author("Ricky Hosfelt <ricky@hosfe.lt>")
        .about("Solution to AoC day_1")
        .subcommand_required(true)
        .subcommand(
            Command::new("part1").about("day_1 part 1").arg(
                Arg::new("input")
                    .short('i')
                    .long("input")
                    .help("/path/to/puzzle.input")
                    .required(true),
            ),
        )
        .subcommand(
            Command::new("part2").about("day_1 part 2").arg(
                Arg::new("input")
                    .short('i')
                    .long("input")
                    .help("/path/to/puzzle.input")
                    .required(true),
            ),
        )
        .get_matches();

    // day_1 part_1
    if let Some(ref commands) = matches.subcommand_matches("part1") {
        if commands.try_contains_id("input")? {
            let total_inputs = read_input_file(
                commands
                    .get_one::<String>("input")
                    .context("Error no value supplied for --input")?,
            )?;

            println!("day_1 part 1: {:?}", part_1(parse_input(&total_inputs)?)?);
        }
    }
    // day_1 part_2
    if let Some(ref commands) = matches.subcommand_matches("part2") {
        if commands.try_contains_id("input")? {
            let total_inputs = read_input_file(
                commands
                    .get_one::<String>("input")
                    .context("Error no value supplied for --input")?,
            )?;

            println!("day_1 part 2: {:?}", part_2(parse_input(&total_inputs)?)?);
        }
    }

    Ok(())
}
