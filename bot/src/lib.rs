mod v1;
mod v2;

pub trait Bot<F: Fn(u8) -> chess::piece::PieceType=fn(u8) -> chess::piece::PieceType> {
    fn init() -> Self;
    fn choose_move(&self, board: &chess::board::Board, color: chess::piece::Color) -> ChosenMove<F>;
}
#[derive(Debug)]
pub enum ChosenMove<F: Fn(u8) -> chess::piece::PieceType = fn(u8) -> chess::piece::PieceType> {
    Normal(chess::position::Position, chess::position::Position, F),
    ShortCastle,
    LongCastle,
}
pub use v1::Bot as V1;
pub use v2::Bot as V2;