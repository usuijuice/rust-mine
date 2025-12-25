use rand::seq::SliceRandom;
use rand::rng;

const SIZE: u32 = 8;

fn main() {
    let mut numbers: Vec<u32> = (1..=SIZE * SIZE).collect();
    numbers.shuffle(&mut rng());

    let mines = &numbers[0..SIZE as usize];

    let mut opened = [false; (SIZE * SIZE) as usize];

    show_game_board(mines, opened);

    while !opened.iter().enumerate().all(|(i, &cell)| {
        let cell_number = (i as u32) + 1;
        if mines.contains(&cell_number) {
            true
        } else {
            cell
        }
    }) {
        println!("Enter coordinates to open (x y): ");

        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Failed to read line");

        let coords: Vec<u32> = input
            .trim()
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();

        if coords.len() != 2 {
            println!("Please enter two numbers for x and y coordinates.");
            continue;
        }

        let (x, y) = (coords[0], coords[1]);

        if x <= 0 || x > SIZE || y <= 0 || y > SIZE {
            println!("Coordinates out of bounds. Please enter values between 1 and {}.", SIZE);
            continue;
        }

        if mines.contains(&((y - 1) * SIZE + x)) {
            println!("Boom! You hit a mine at ({}, {}). Game Over!", x, y);
            break;
        } else {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;

                    if nx > 0 && nx <= SIZE as i32 && ny > 0 && ny <= SIZE as i32 {
                        let neighbor_index = ((ny as u32 - 1) * SIZE + (nx as u32) - 1) as usize;
                        opened[neighbor_index] = true;
                    }
                }
            }
            show_game_board(mines,opened);
        }
    }

    let is_cleared = opened.iter().enumerate().all(|(i, &cell)| {
        let cell_number = (i as u32) + 1;
        if mines.contains(&cell_number) {
            true
        } else {
            cell
        }
    });

    if is_cleared {
        println!("Congratulations! You cleared the minefield!");
    }

    println!("Final Mine Map:");
    show_mine_map(mines);
}

fn show_mine_map(mines: &[u32]) {
    for y in 0..=SIZE {
        for x in 0..=SIZE {
            if x == 0 && y == 0 {
                print!("   ");
                continue;
            }

            if y == 0 {
                print!(" {x} ");
                continue;
            }
            if x == 0 {
                print!(" {y} ");
                continue;
            }

            let cell_number = (y - 1) * SIZE + x;
            if mines.contains(&cell_number) {
                print!(" * ");
            } else {
                print!(" . ");
            }
        }
        println!();
    }
}

fn show_game_board(mines: &[u32], opened: [bool; (SIZE * SIZE) as usize]) {
    for y in 0..=SIZE {
        for x in 0..=SIZE {
            if x == 0 && y == 0 {
                print!("   ");
                continue;
            }

            if y == 0 {
                print!(" {x} ");
                continue;
            }
            if x == 0 {
                print!(" {y} ");
                continue;
            }

            let cell_number = (y - 1) * SIZE + x;

            if !mines.contains(&cell_number) && opened[(cell_number - 1) as usize] {
                let count = calc_adjacent_mines(x, y, mines);
                if count > 0 {
                    print!(" {count} ");
                } else {
                    print!("   ");
                }
            } else {
                print!(" x ");
            }
        }
        println!();
    }
}

fn calc_adjacent_mines(x: u32, y: u32, mines: &[u32]) -> u32 {
    let mut count = 0;

    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }

            let nx = x as i32 + dx;
            let ny = y as i32 + dy;

            if nx > 0 && nx <= SIZE as i32 && ny > 0 && ny <= SIZE as i32 {
                let cell_number = (ny as u32 - 1) * SIZE + (nx as u32);
                if mines.contains(&cell_number) {
                    count += 1;
                }
            }
        }
    }

    count
}