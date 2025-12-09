use std::fs::File;
use std::io::{self, BufRead};

pub fn main() -> io::Result<()> {
    let path = "src/day_3_input.txt";

    part_1(io::BufReader::new(File::open(path)?))?;

    part_2(io::BufReader::new(File::open(path)?))?;

    Ok(())
}

fn part_1(reader: io::BufReader<File>) -> io::Result<()> {
    // Implementation for part 1

    let mut joltage_ratings: Vec<i32> = Vec::new();

    for line in reader.lines() {
        let line = line?;

        let line_length: usize = line.len();

        let mut highest_left_value: i8 = 0;
        let mut highest_right_value: i8 = 0;

        let mut left_value_index: usize = 0;
        // let mut right_value_index: usize = 0;

        for i in 0..(line_length - 1) {
            let _index_value: i8 = line.chars().nth(i).unwrap().to_digit(10).unwrap() as i8;

            if _index_value > highest_left_value {
                highest_left_value = _index_value;
                left_value_index = i;
            }
        }

        for i in (left_value_index + 1)..(line_length) {
            let _index_value: i8 = line.chars().nth(i).unwrap().to_digit(10).unwrap() as i8;

            if _index_value > highest_right_value {
                highest_right_value = _index_value;
                // right_value_index = i;
            }
        }

        let helper_string: String = format!("{}{}", highest_left_value, highest_right_value);

        // println!(
        //     "[P1]Left Highest: {} at {}, Right Highest: {} at {}; Equals: {}",
        //     highest_left_value,
        //     left_value_index,
        //     highest_right_value,
        //     right_value_index,
        //     helper_string
        // );

        joltage_ratings.push(helper_string.parse::<i32>().unwrap());
    }

    let total_joltage_rating: i32 = joltage_ratings.iter().sum();

    println!("[P1] Total Joltage Rating: {}", total_joltage_rating);

    Ok(())
}

fn part_2(reader: io::BufReader<File>) -> io::Result<()> {
    // Implementation for part 2

    let mut joltage_ratings: Vec<i64> = Vec::new();

    for line in reader.lines() {
        let line = line?;

        let mut start_position: usize = 0;

        let mut highest_twelve: Vec<i64> = Vec::new();

        for vector_index in 0..12 {
            let mut highest_value: i64 = 0;
            for line_index in start_position..line.len() - (11 - vector_index) {
                let _index_value: i64 =
                    line.chars().nth(line_index).unwrap().to_digit(10).unwrap() as i64;

                if _index_value > highest_value {
                    highest_value = _index_value;
                    start_position = line_index + 1;
                }
            }
            highest_twelve.push(highest_value);
        }

        let helper_string: String = highest_twelve
            .iter()
            .map(|x| x.to_string())
            .collect::<String>();

        // println!("[P2] Highest Twelve Combined: {}", helper_string);

        joltage_ratings.push(helper_string.parse::<i64>().unwrap());
    }

    // println!("[P2] Joltage ratings: {:?}", joltage_ratings);

    let total_joltage_rating: i64 = joltage_ratings.iter().sum();

    println!("[P2] Total Joltage Rating: {}", total_joltage_rating);

    Ok(())
}
