use std::fs::File;
use std::io::{self, BufRead};
use std::ops::RangeInclusive;

pub fn main() -> io::Result<()> {
    let path = "src/day_5_input.txt";

    part_1(io::BufReader::new(File::open(path)?))?;

    part_2(io::BufReader::new(File::open(path)?))?;

    Ok(())
}

fn part_1(reader: io::BufReader<File>) -> io::Result<()> {
    // Implementation for part 1

    let mut _ranges: Vec<RangeInclusive<i64>> = Vec::new();
    let mut _fresh_counter: i64 = 0;

    let mut _reached_empty_line: bool = false;

    for lines in reader.lines() {
        let line = lines?;

        if !_reached_empty_line {
            if let Some((first_number, second_number)) = line.split_once("-") {
                _ranges
                    .push(first_number.parse().unwrap_or(0)..=second_number.parse().unwrap_or(0));
            } else {
                // println!("[P1] Reached empty line!");
                _reached_empty_line = true;
            }
        }

        if _reached_empty_line {
            let current_number: i64 = line.parse().unwrap_or(0);

            let mut is_fresh: bool = false;

            for range in &_ranges {
                if range.contains(&current_number) {
                    is_fresh = true;
                    break;
                }
            }

            if is_fresh {
                _fresh_counter += 1;
            }
        }
    }

    println!("[P1] Fresh numbers count: {}", _fresh_counter);

    Ok(())
}

fn part_2(reader: io::BufReader<File>) -> io::Result<()> {
    // Implementation for part 2
    let mut _ranges: Vec<RangeInclusive<i64>> = Vec::new();

    let mut _reached_empty_line: bool = false;

    for lines in reader.lines() {
        let line = lines?;

        if !_reached_empty_line {
            if let Some((first_number, second_number)) = line.split_once("-") {
                _ranges
                    .push(first_number.parse().unwrap_or(0)..=second_number.parse().unwrap_or(0));
            } else {
                // println!("[P2] Reached empty line!");
                break;
            }
        }
    }

    // Sort ranges by start point
    let mut sorted_ranges = _ranges.clone();
    sorted_ranges.sort_by_key(|r| *r.start());

    // Merge overlapping ranges
    let mut merged: Vec<RangeInclusive<i64>> = Vec::new();
    for range in sorted_ranges {
        if let Some(last) = merged.last_mut() {
            if range.start() <= &(last.end() + 1) {
                // Overlapping or adjacent, merge them
                let new_end = (*last.end()).max(*range.end());
                *last = *last.start()..=new_end;
            } else {
                merged.push(range);
            }
        } else {
            merged.push(range);
        }
    }

    // Count total numbers across merged ranges
    let mut _fresh_counter: i64 = 0;
    for range in &merged {
        _fresh_counter += range.end() - range.start() + 1;
    }

    println!("[P2] Fresh numbers count: {}", _fresh_counter);

    Ok(())
}
