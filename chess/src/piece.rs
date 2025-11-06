#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum PieceType {
    Pawn, Bishop, Knight, Rook, Queen, King,
}
impl PieceType {
    pub const fn points(&self) -> u8 {
        match self {
            PieceType::Pawn => 1,
            PieceType::Bishop => 3,
            PieceType::Knight => 3,
            PieceType::Rook => 5,
            PieceType::Queen => 8,
            PieceType::King => u8::MAX,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Color { White, Black }
impl Color {
    pub const fn other(&self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
    pub const fn const_eq(&self, other: Self) -> bool {
        match (self, other) {
            (Self::White, Self::White) | (Self::Black, Self::Black) => true,
            _ => false,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Piece {
    pub r#type: PieceType,
    pub color: Color,
    pub has_moved: bool,
}