pub struct Bot;
impl Bot {
    pub fn do_move(&self, board: &chess::board::Board, color: chess::piece::Color) -> ChosenMove {
        let response = board.all_legal_moves(color);
        if response.1 { return ChosenMove::ShortCastle }
        if response.2 { return ChosenMove::LongCastle }
        ChosenMove::Normal(response.0[0].0, response.0[0].1)
    }
}
#[derive(Debug)]
pub enum ChosenMove {
    Normal(chess::position::Position, chess::position::Position),
    ShortCastle,
    LongCastle,
}