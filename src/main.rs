use chess::position::Position;
use bot::Bot;

fn main() {
    let mut board = chess::board::Board::init();
    board.print();
    let mut current_col = chess::piece::Color::White;
    let mut input = std::io::stdin().lines();
    #[allow(unused_mut)]
    let mut bot = bot::V2::init();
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
                        let bot_move = bot.choose_move(&board, current_col);
                        println!("{:?}", bot_move);
                        match bot_move {
                            bot::ChosenMove::Normal(from, to, promotion_callback) => {
                                board.make_move(from, to, current_col, promotion_callback).expect("bot made an illegal move");
                            }
                            bot::ChosenMove::LongCastle => {
                                assert!(board.castle(current_col, true), "bot made an illegal move");
                            }
                            bot::ChosenMove::ShortCastle => {
                                assert!(board.castle(current_col, false), "bot made an illegal move");
                            }
                        }
                        current_col = current_col.other();
                        if board.in_check(current_col) {
                            println!("check");
                        }
                        board.print()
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