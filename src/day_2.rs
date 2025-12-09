use std::fs::File;
use std::io::{self, Read};

pub fn main() -> io::Result<()> {
    let path = "src/day_2_input.txt";

    part_1(io::BufReader::new(File::open(path)?))?;
    part_2(io::BufReader::new(File::open(path)?))?;

    Ok(())
}

fn part_1(reader: io::BufReader<File>) -> io::Result<()> {
    let mut line = String::new();
    reader.get_ref().read_to_string(&mut line)?;
    // Remove any trailing newline
    let line = line.trim();
    let mut invalid_ids = Vec::new();

    for range_str in line.split(',') {
        if let Some((first, last)) = range_str.split_once('-') {
            let first_num: i64 = first.parse().unwrap_or(0);
            let last_num: i64 = last.parse().unwrap_or(0);

            for n in first_num..=last_num {
                let s = n.to_string();
                let num_length: usize = s.len();

                let (first_half, second_half) = s.split_at(num_length / 2);

                if first_half.contains(second_half) {
                    invalid_ids.push(n);
                    continue;
                }
            }
        } else {
            println!("Invalid range format: {}", range_str);
        }
    }

    let sum_of_invalid_ids: i64 = invalid_ids.iter().sum();
    println!("[P1] Sum of invalid IDs: {}", sum_of_invalid_ids);

    Ok(())
}

fn part_2(reader: io::BufReader<File>) -> io::Result<()> {
    let mut line = String::new();
    reader.get_ref().read_to_string(&mut line)?;
    // Remove any trailing newline
    let line = line.trim();
    let mut invalid_ids = Vec::new();

    for range_str in line.split(',') {
        if let Some((first, last)) = range_str.split_once('-') {
            let first_num: i64 = first.parse().unwrap_or(0);
            let last_num: i64 = last.parse().unwrap_or(0);

            for n in first_num..=last_num {
                let s = n.to_string();
                let num_length: usize = s.len();

                for k in 1..=num_length / 2 {
                    if num_length % k == 0 {
                        let pattern = &s[0..k];
                        if s == pattern.repeat(num_length / k) {
                            invalid_ids.push(n);
                            break;
                        }
                    }
                }
            }
        } else {
            println!("Invalid range format: {}", range_str);
        }
    }

    invalid_ids.sort();
    invalid_ids.dedup();

    // if !invalid_ids.is_empty() {
    //     println!("Invalid IDs {:?}", invalid_ids);
    // } else {
    //     println!("No invalid IDs found");
    // }

    let sum_of_invalid_ids: i64 = invalid_ids.iter().sum();
    println!("[P2] Sum of invalid IDs: {}", sum_of_invalid_ids);

    Ok(())
}
