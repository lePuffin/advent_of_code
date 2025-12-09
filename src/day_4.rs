use std::fs::File;
use std::io::{self, BufRead};

pub fn main() -> io::Result<()> {
    let path = "src/day_4_input.txt";

    part_1(io::BufReader::new(File::open(path)?))?;

    part_2(io::BufReader::new(File::open(path)?))?;

    Ok(())
}

fn part_1(reader: io::BufReader<File>) -> io::Result<()> {
    // Implementation for part 1
    let mut roll_counter: i32 = 0;

    let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;

    for (line_number, line) in lines.iter().enumerate() {
        let prev_line = if line_number > 0 {
            Some(&lines[line_number - 1])
        } else {
            None
        };

        let current_line = line;

        let next_line = if line_number < lines.len() - 1 {
            Some(&lines[line_number + 1])
        } else {
            None
        };

        // Convert to char vectors if needed
        let prev_chars: Option<Vec<char>> = prev_line.map(|l| l.chars().collect());
        let current_chars: Vec<char> = current_line.chars().collect();
        let next_chars: Option<Vec<char>> = next_line.map(|l| l.chars().collect());

        // Now you can access prev_chars, current_chars, next_chars
        // println!("[P1] Processing line {}: {}", line_number, current_line);

        for i in 0..current_line.len() {
            let mut adjacent_rolls: i32 = 0;

            if current_chars[i] == '@' {
                if i.checked_sub(1).and_then(|idx| current_chars.get(idx)) == Some(&'@') {
                    adjacent_rolls += 1;
                }

                if current_chars.get(i + 1) == Some(&'@') {
                    adjacent_rolls += 1;
                }

                if let Some(prev) = &prev_chars {
                    if prev.get(i) == Some(&'@') {
                        adjacent_rolls += 1;
                    }

                    if i.checked_sub(1).and_then(|idx| prev.get(idx)) == Some(&'@') {
                        adjacent_rolls += 1;
                    }

                    if prev.get(i + 1) == Some(&'@') {
                        adjacent_rolls += 1;
                    }
                }

                if let Some(next) = &next_chars {
                    if next.get(i) == Some(&'@') {
                        adjacent_rolls += 1;
                    }

                    if i.checked_sub(1).and_then(|idx| next.get(idx)) == Some(&'@') {
                        adjacent_rolls += 1;
                    }

                    if next.get(i + 1) == Some(&'@') {
                        adjacent_rolls += 1;
                    }
                }

                if adjacent_rolls >= 4 {
                    continue;
                }

                roll_counter += 1;
            }
        }
    }

    println!("[P1] Total rolls found: {}", roll_counter);

    Ok(())
}

fn part_2(reader: io::BufReader<File>) -> io::Result<()> {
    // Implementation for part 2
    let mut roll_counter: i32 = 0;

    let mut lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;

    loop {
        let mut removed_rolls: bool = false;

        for line_number in 0..lines.len() {
            let prev_line = if line_number > 0 {
                Some(&lines[line_number - 1])
            } else {
                None
            };

            let current_line = &lines[line_number];

            let next_line = if line_number < lines.len() - 1 {
                Some(&lines[line_number + 1])
            } else {
                None
            };

            // Convert to char vectors if needed
            let prev_chars: Option<Vec<char>> = prev_line.map(|l| l.chars().collect());
            let current_chars: Vec<char> = current_line.chars().collect();
            let next_chars: Option<Vec<char>> = next_line.map(|l| l.chars().collect());

            // Now you can access prev_chars, current_chars, next_chars
            // println!("[P1] Processing line {}: {}", line_number, current_line);

            for i in 0..current_line.len() {
                let mut adjacent_rolls: i32 = 0;

                if current_chars[i] == '@' {
                    if i.checked_sub(1).and_then(|idx| current_chars.get(idx)) == Some(&'@') {
                        adjacent_rolls += 1;
                    }

                    if current_chars.get(i + 1) == Some(&'@') {
                        adjacent_rolls += 1;
                    }

                    if let Some(prev) = &prev_chars {
                        if prev.get(i) == Some(&'@') {
                            adjacent_rolls += 1;
                        }

                        if i.checked_sub(1).and_then(|idx| prev.get(idx)) == Some(&'@') {
                            adjacent_rolls += 1;
                        }

                        if prev.get(i + 1) == Some(&'@') {
                            adjacent_rolls += 1;
                        }
                    }

                    if let Some(next) = &next_chars {
                        if next.get(i) == Some(&'@') {
                            adjacent_rolls += 1;
                        }

                        if i.checked_sub(1).and_then(|idx| next.get(idx)) == Some(&'@') {
                            adjacent_rolls += 1;
                        }

                        if next.get(i + 1) == Some(&'@') {
                            adjacent_rolls += 1;
                        }
                    }

                    if adjacent_rolls >= 4 {
                        continue;
                    }

                    lines[line_number].replace_range(i..=i, "x");
                    removed_rolls = true;
                    roll_counter += 1;
                }
            }
        }

        if removed_rolls == false {
            break;
        }
    }

    println!("[P1] Total rolls found: {}", roll_counter);

    Ok(())
}
