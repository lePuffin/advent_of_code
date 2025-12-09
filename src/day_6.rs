use std::fs::File;
use std::io::{self, BufRead};

pub fn main() -> io::Result<()> {
    let file_path = "src/day_6_input.txt";

    part_1(file_path)?;

    part_2(file_path)?;

    Ok(())
}

fn part_1(file_path: &str) -> io::Result<()> {
    // Implementation for part 1
    let mut found_new_line: bool = false;
    let mut total_sum_of_numbers: i64 = 0;

    let mut lines_indexes: Vec<usize> = Vec::new();

    while found_new_line == false {
        let mut lines_numbers: Vec<i64> = Vec::new();

        let file: io::BufReader<File> = io::BufReader::new(File::open(file_path)?);

        if lines_indexes.len() == 0 {
            let add_this_many_lines: usize =
                io::BufReader::new(File::open(file_path)?).lines().count();
            for _ in 0..add_this_many_lines {
                lines_indexes.push(0);
            }
        }

        for (line_index, line) in file.lines().enumerate() {
            let line = line?;

            // Process each line as needed
            let mut current_number_string: String = String::new();

            loop {
                let line_char = line.chars().nth(lines_indexes[line_index]).unwrap_or('\0');

                if line_char.is_whitespace() {
                    if line_char == '\n' {
                        break;
                    }
                    if line_char == '\0' {
                        break;
                    }
                }

                if lines_indexes[line_index] >= line.len() {
                    break;
                }

                // println!(
                //     "[P1] Line {} Char {} at Index {}",
                //     line_index, line_char, lines_indexes[line_index]
                // );

                current_number_string
                    .push(line.chars().nth(lines_indexes[line_index]).unwrap_or('\0'));

                lines_indexes[line_index] += 1;

                if current_number_string.ends_with(' ') {
                    current_number_string = current_number_string.trim().to_string();
                    if current_number_string.starts_with(|c: char| c.is_digit(10))
                        || current_number_string.starts_with('*')
                        || current_number_string.starts_with('+')
                    {
                        break;
                    }
                }
            }

            if current_number_string.is_empty() {
                found_new_line = true;
                break;
            }

            // println!("[P1] Found number: {}", current_number_string);

            if current_number_string.chars().all(|c| c.is_digit(10)) {
                lines_numbers.push(current_number_string.parse().unwrap_or(0));
            } else if current_number_string.chars().nth(0).unwrap() == '*' {
                // println!(
                //     "[P1] Multiplying numbers: {:?}; Result: {}",
                //     lines_numbers,
                //     lines_numbers.iter().product::<i64>()
                // );
                total_sum_of_numbers += lines_numbers.iter().product::<i64>();
            } else if current_number_string.chars().nth(0).unwrap() == '+' {
                // println!(
                //     "[P1] Adding numbers: {:?}; Result: {}",
                //     lines_numbers,
                //     lines_numbers.iter().sum::<i64>()
                // );
                total_sum_of_numbers += lines_numbers.iter().sum::<i64>();
            }
        }

        if found_new_line {
            break;
        }
    }

    println!("[P1] Total Sum of Numbers: {}", total_sum_of_numbers);

    Ok(())
}

fn part_2(file_path: &str) -> io::Result<()> {
    // Implementation for part 2
    let mut grand_total: i128 = 0;

    let mut lines_indexes: Vec<usize> = Vec::new();

    let mut total_line_length: usize = 0;
    let mut column_numbers: Vec<i128> = Vec::new();

    loop {
        if lines_indexes.len() == 0 {
            let tmp_file: io::BufReader<File> = io::BufReader::new(File::open(file_path)?);
            for line in tmp_file.lines() {
                total_line_length = line?.len();
                lines_indexes.push(1);
            }

            println!("[P2] Total line length: {}", total_line_length);
        }

        let mut column_number: String = String::new();

        let file: io::BufReader<File> = io::BufReader::new(File::open(file_path)?);

        // Placeholder for part 2 logic
        for (line_index, line) in file.lines().enumerate() {
            let line = line?;
            let line_length: usize = line.len();

            column_number.push(
                line.chars()
                    .nth(line_length - lines_indexes[line_index])
                    .unwrap_or('\0'),
            );

            lines_indexes[line_index] += 1;
        }

        column_number = column_number.trim().to_string();
        // println!("[P2] Column Number: {}", column_number);

        if column_number.is_empty() {
            continue;
        }

        if column_number.chars().all(|c| c.is_ascii_digit()) {
            // Process digit characters as needed
            column_numbers.push(column_number.parse::<i128>().unwrap_or(0));

            // println!("[P2] Column numbers found: {:?}", column_numbers);
        } else {
            // Handle non-digit characters as needed
            if column_number.ends_with('*') {
                column_number.pop();
                column_number = column_number.trim().to_string();

                if column_number.chars().all(|c| c.is_ascii_digit()) {
                    column_numbers.push(column_number.parse::<i128>().unwrap_or(0));
                }

                println!(
                    "[P2] Column numbers found: {:?}; product: {}",
                    column_numbers,
                    column_numbers.iter().sum::<i128>()
                );

                grand_total += column_numbers.iter().product::<i128>();

                column_numbers.clear();
            } else if column_number.ends_with('+') {
                column_number.pop();
                column_number = column_number.trim().to_string();

                if column_number.chars().all(|c| c.is_ascii_digit()) {
                    column_numbers.push(column_number.parse::<i128>().unwrap_or(0));
                }

                println!(
                    "[P2] Column numbers found: {:?}; sum: {}",
                    column_numbers,
                    column_numbers.iter().sum::<i128>()
                );

                grand_total += column_numbers.iter().sum::<i128>();

                column_numbers.clear();
            }
        }

        if lines_indexes.iter().any(|c| c > &total_line_length) {
            println!("[P2] Reached end of lines.");
            break;
        }
    }

    println!("[P2] Grand Total of Numbers: {}", grand_total);

    Ok(())
}
