use std::io::{self};

// Data structure to represent the Anfield
#[derive(Debug)]
pub struct Anfield {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<Vec<char>>,
}

// Data structure to represent a Piece
#[derive(Debug)]
pub struct Piece {
    pub width: usize,
    pub height: usize,
    pub shape: Vec<Vec<char>>,
}

// Data structure to represent a Player (Robot)
#[derive(Debug)]
pub struct Player {
    pub symbol1: char,
    pub symbol2: char,
}

// Data structure to represent the current Round
#[derive(Debug)]
pub struct Round {
    pub anfield: Anfield,
    pub current_piece: Piece,
    pub robot: Player,
    pub opponent: Player,
}

pub fn parse_anfield(
    line: &String,
    anfield_dimensions: &mut Vec<usize>,
    lines: &mut io::Lines<io::StdinLock<'_>>,
    anfield_grid: &mut Vec<Vec<char>>,
) {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let width = parts[1].parse().expect("Error while parsing");
    let height: usize = parts[2]
        .trim_end_matches(':')
        .parse()
        .expect("Failed to parse height");
    *anfield_dimensions = [width, height].to_vec();
    let _ = lines.next().expect("Failed to skip number line");

    for _ in 0..height {
        if let Some(board_line) = lines.next() {
            let board_line = board_line.expect("Failed to read board line");
            let chars: Vec<char> = board_line[4..].chars().collect();
            anfield_grid.push(chars);
        }
    }
}

pub fn parse_piece(
    line: String,
    piece_dimensions: &mut Vec<usize>,
    lines: &mut io::Lines<io::StdinLock<'_>>,
    piece_shape: &mut Vec<Vec<char>>,
) {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let width = parts[1].parse().expect("Error while parsing");
    let height: usize = parts[2]
        .trim_end_matches(':')
        .parse()
        .expect("Failed to parse piece height");

    *piece_dimensions = [width, height].to_vec();

    for _ in 0..height {
        if let Some(piece_line) = lines.next() {
            let piece_line = piece_line.expect("Failed to read piece line");
            let chars: Vec<char> = piece_line.chars().collect();
            piece_shape.push(chars);
        }
    }
}
