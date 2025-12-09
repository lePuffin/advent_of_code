use std::fs::File;
use std::io::{self, BufRead};

pub fn main() -> io::Result<()> {
    let path = "src/day_1_input.txt";

    part_1(io::BufReader::new(File::open(path)?))?;

    part_2(io::BufReader::new(File::open(path)?))?;

    Ok(())
}

fn part_1(reader: io::BufReader<File>) -> io::Result<()> {
    let mut zero_counter: i32 = 0;
    let mut lock_counter: i32 = 50;

    // Implementation for part 1
    for line in reader.lines() {
        let line = line?;
        if let Some((first, rest)) = line.chars().next().map(|c| (c, &line[1..])) {
            // println!("Letter: {}, Number: {}", first, rest);
            // You can further process 'first' as char and 'rest' as &str (number)

            if first.to_lowercase().next() == Some('l') {
                lock_counter -= rest.parse::<i32>().unwrap_or(0);
            }

            if first.to_lowercase().next() == Some('r') {
                lock_counter += rest.parse::<i32>().unwrap_or(0);
            }

            if lock_counter < 0 {
                let times: i32 = (-lock_counter + 99) / 100;

                lock_counter += times * 100;
            } else if lock_counter >= 100 {
                let times: i32 = lock_counter / 100;

                lock_counter -= times * 100;
            }

            if lock_counter == 0 {
                zero_counter += 1;
            }
        } else {
            println!("[P1] Empty line or invalid format");
        }
    }

    println!("[P1] Number of times lock reached zero: {}", zero_counter);
    println!("[P1] Final lock position: {}", lock_counter);

    Ok(())
}

fn part_2(reader: io::BufReader<File>) -> io::Result<()> {
    let mut zero_counter: i32 = 0;
    let mut lock_counter: i32 = 50;

    // Implementation for part 1
    for line in reader.lines() {
        let line = line?;
        if let Some((first, rest)) = line.chars().next().map(|c| (c, &line[1..])) {
            // println!("Letter: {}, Number: {}", first, rest);
            // You can further process 'first' as char and 'rest' as &str (number)

            let original_lock: i32 = lock_counter;

            if first.to_lowercase().next() == Some('l') {
                lock_counter -= rest.parse::<i32>().unwrap_or(0);
            }

            if first.to_lowercase().next() == Some('r') {
                lock_counter += rest.parse::<i32>().unwrap_or(0);
            }

            if lock_counter < 0 {
                let times: i32 = (-lock_counter + 99) / 100;

                lock_counter += times * 100;

                zero_counter += times;

                if original_lock == 0 {
                    zero_counter -= 1;
                }
            } else if lock_counter >= 100 {
                let times: i32 = lock_counter / 100;

                if lock_counter == 100 * times {
                    zero_counter -= 1;
                }

                lock_counter -= times * 100;

                zero_counter += times;
            }

            if lock_counter == 0 {
                zero_counter += 1;
            }
        } else {
            println!("[P2] Empty line or invalid format");
        }
    }

    println!("[P2] Number of times lock reached zero: {}", zero_counter);
    println!("[P2] Final lock position: {}", lock_counter);

    Ok(())
}
