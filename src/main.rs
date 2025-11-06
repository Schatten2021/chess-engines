use chess::position::Position;

fn main() {
    let mut board = chess::board::Board::init();
    // let positions = unsafe {[
    //     // e4
    //     Position::new_unchecked(1, 4),
    //     Position::new_unchecked(3, 4),
    //     // e5
    //     Position::new_unchecked(6, 4),
    //     Position::new_unchecked(4, 4),
    //     // knight f3
    //     Position::new_unchecked(0, 6),
    //     Position::new_unchecked(2,5),
    //     // knight c6
    //     Position::new_unchecked(7, 1),
    //     Position::new_unchecked(5, 2),
    //     // knight c3
    //     Position::new_unchecked(0, 1),
    //     Position::new_unchecked(2, 2),
    //     // knight f6
    //     Position::new_unchecked(7, 6),
    //     Position::new_unchecked(5, 5),
    //     // d4
    //     Position::new_unchecked(1, 3),
    //     Position::new_unchecked(3,3),
    //     // exd4
    //     Position::new_unchecked(4,4),
    //     Position::new_unchecked(3,3),
    // ]};
    board.print();
    let mut current_col = chess::piece::Color::White;
    // for v in positions.chunks_exact(2) {
    //     let &[from, to] = v else {unreachable!()};
    //     if let Err(e) = board.make_move(from, to, current_col, |_| chess::piece::PieceType::Queen) {
    //         eprintln!("{e}");
    //         break;
    //     } else {
    //         board.print();
    //         current_col = current_col.other();
    //     }
    // }
    let mut input = std::io::stdin().lines();
    while let Some(Ok(line)) = input.next() {
        match parse(line) {
            Err("short-castle") => {
                if !board.castle(current_col, false) {
                    eprintln!("can't castle short");
                } else {
                    board.print();
                    current_col = current_col.other();
                    if board.in_check(current_col) {
                        println!("check");
                    }
                    println!("{current_col:?} to move");
                }
            }
            Err("long-castle") => {
                if !board.castle(current_col, true) {
                    eprintln!("cannot castle long");
                } else {
                    board.print();
                    current_col = current_col.other();
                    if board.in_check(current_col) {
                        println!("check");
                    }
                    println!("{current_col:?} to move");
                }
            }
            Err(e) => eprintln!("{e}"),
            Ok((from, to)) => {
                match board.make_move(from, to, current_col, |_| chess::piece::PieceType::Queen) {
                    Err(e) => eprintln!("{e}"),
                    Ok(()) => {
                        board.print();
                        current_col = current_col.other();
                        if board.in_check(current_col) {
                            println!("check");
                        }
                        println!("{current_col:?} to move");
                    }
                }

            }
        }
    }
    println!("Hello, world!");
}

fn parse(line: String) -> Result<(Position, Position), &'static str> {
    let mut char_iter = line.chars();
    let Some(source_col) = char_iter.next() else { return Err("Unexpected EOF")};
    if !('a' <= source_col && 'h' >= source_col) {
        if line == "O - O - O" { return Err("long-castle") }
        if line.starts_with("O - O") { return Err("short-castle") }
        return Err("Invalid source column")
    };
    let source_col = source_col as u8 - 'a' as u8;

    let Some(source_row) = char_iter.next() else { return Err("Unexpected EOF")};
    if !('1' <= source_row && '8' >= source_row) { return Err("Invalid source row") };
    let source_row = source_row.to_string().parse::<u8>().unwrap() - 1;

    if " -> ".chars().zip(&mut char_iter).any(|(a,b)| a != b) {
        return Err("missing mapping arrow \" -> \"")
    }

    let Some(target_col) = char_iter.next() else { return Err("Unexpected EOF")};
    if !('a' <= target_col && 'h' >= target_col) { return Err("Invalid target column") };
    let target_col = target_col as u8 - 'a' as u8;

    let Some(target_row) = char_iter.next() else { return Err("Unexpected EOF")};
    if !('1' <= target_row && '8' >= target_row) { return Err("Invalid target row") };
    let target_row = target_row.to_string().parse::<u8>().unwrap() - 1;

    Ok(unsafe { (Position::new_unchecked(source_row, source_col), Position::new_unchecked(target_row, target_col)) })
}