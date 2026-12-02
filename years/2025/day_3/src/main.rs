use std::{fs::File, io::prelude::*, num::ParseIntError};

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

fn parse_input(input: &str) -> Result<Vec<Vec<usize>>, anyhow::Error> {
    let mut banks = vec![];

    for line in input.lines() {
        banks.push(
            line.trim()
                .split("")
                .filter(|s| *s != "")
                .map(|x| x.parse::<usize>())
                .collect::<Result<Vec<usize>, ParseIntError>>()?,
        )
    }

    Ok(banks)
}

fn part_1(banks: Vec<Vec<usize>>) -> Result<usize, anyhow::Error> {
    let mut final_power = 0;

    for bank in banks.iter() {
        let mut first = 0;
        let mut first_index = 0;

        bank[..bank.len() - 1]
            .into_iter()
            .enumerate()
            .for_each(|(index, first_num)| {
                if *first_num > first {
                    first = *first_num;
                    first_index = index;
                }
            });

        let after_first = bank[first_index + 1..].to_vec();
        let second = after_first.into_iter().max().unwrap_or(0);

        let highest_voltage = format!("{first}{second}");

        final_power += highest_voltage.parse::<usize>()?;
    }

    Ok(final_power)
}

fn part_2(banks: Vec<Vec<usize>>) -> Result<usize, anyhow::Error> {
    // make the search space 11 from the end on the first go
    // find the max number in that space
    // then the next search space with 1 found digit is 10 from the end
    // keep going in that fashion where the search space takes into account theres
    // enough numbers remaining as well as the numbers already found
    let mut final_number = 0;

    for bank in banks.iter() {
        let mut number = String::new();
        let mut max = 0;
        let mut max_index = 0;

        while number.len() < 12 {
            let last_index = if number.len() == 11 {
                bank.len()
            } else {
                max_index + (12 - number.len())
            };

            let search_space = bank[max_index..last_index].to_vec();
            let mut index_max = 0;
            for (index, number) in search_space.iter().enumerate() {
                if *number > max {
                    max = *number;
                    index_max = index;
                }
            }

            max_index += (index_max + 1);
            number = format!("{number}{max}");
            println!("{number}");
            max = 0;
        }

        println!("{number}");
    }

    Ok(final_number)
}

fn main() -> Result<(), anyhow::Error> {
    let matches = Command::new("AoC 2022: day_3")
        .version("1.0")
        .author("Ricky Hosfelt <ricky@hosfe.lt>")
        .about("Solution to AoC day_3")
        .subcommand_required(true)
        .subcommand(
            Command::new("part1").about("day_3 part 1").arg(
                Arg::new("input")
                    .short('i')
                    .long("input")
                    .help("/path/to/puzzle.input")
                    .required(true),
            ),
        )
        .subcommand(
            Command::new("part2").about("day_3 part 2").arg(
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

            println!("day_3 part 1: {:?}", part_1(parse_input(&total_inputs)?)?);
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

            println!("day_3 part 2: {:?}", part_2(parse_input(&total_inputs)?)?);
        }
    }

    Ok(())
}
