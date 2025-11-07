use crate::piece::{Color, Piece, PieceType};
use crate::position::Position;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct Board([Option<Piece>;64]);

impl Board {
    pub const fn init() -> Self {
        macro_rules! piece {
            ($color:ident: $piece:ident) => {
                Some(crate::piece::Piece { 
                    r#type: crate::piece::PieceType::$piece,
                    color: crate::piece::Color::$color,
                    has_moved: false,
                })
            };
        }
        Self([
            piece!(White: Rook), piece!(White: Knight), piece!(White: Bishop), piece!(White: Queen), piece!(White: King), piece!(White: Bishop), piece!(White: Knight), piece!(White: Rook), 
            piece!(White: Pawn), piece!(White: Pawn), piece!(White: Pawn), piece!(White: Pawn), piece!(White: Pawn), piece!(White: Pawn), piece!(White: Pawn), piece!(White: Pawn), 
            None, None, None, None, None, None, None, None, 
            None, None, None, None, None, None, None, None, 
            None, None, None, None, None, None, None, None, 
            None, None, None, None, None, None, None, None, 
            piece!(Black: Pawn), piece!(Black: Pawn), piece!(Black: Pawn), piece!(Black: Pawn), piece!(Black: Pawn), piece!(Black: Pawn), piece!(Black: Pawn), piece!(Black: Pawn), 
            piece!(Black: Rook), piece!(Black: Knight), piece!(Black: Bishop), piece!(Black: Queen), piece!(Black: King), piece!(Black: Bishop), piece!(Black: Knight), piece!(Black: Rook),
        ])
    }
}
impl Default for Board {
    fn default() -> Self {
        Self::init()
    }
}
impl core::ops::Index<Position> for Board {
    type Output = Option<Piece>;
    fn index(&self, index: Position) -> &Self::Output {
        self.piece_at(index)
    }
}
impl core::ops::IndexMut<Position> for Board {
    fn index_mut(&mut self, index: Position) -> &mut Self::Output {
        self.piece_at_mut(index)
    }
}
impl Board {
    pub const fn piece_at(&self, index: Position) -> &Option<Piece> {
        &self.0[index.linear_idx()]
    }
    pub const fn piece_at_mut(&mut self, index: Position) -> &mut Option<Piece> {
        &mut self.0[index.linear_idx()]
    }
    const fn commit_move(&mut self, from: Position, to: Position) {
        *self.piece_at_mut(to) = *self.piece_at(from);
        if let Some(v) = self.piece_at_mut(to) { v.has_moved = true }
        *self.piece_at_mut(from) = None;
    }
}
impl Board {
    pub const fn is_legal(&self, from: Position, to: Position, color: Color) -> Result<(), IllegalMove> {
        let Some(piece) = *self.piece_at(from) else { return Err(IllegalMove::SourceEmpty) };
        if !piece.color.const_eq(color) { return Err(IllegalMove::SourceEmpty) };
        if let Err(e) = self.check_movement(from, to, color, piece) { return Err(e) };
        let mut new_self = self.clone();
        new_self.commit_move(from, to);
        if new_self.in_check(color) {
            return Err(IllegalMove::InCheck)
        }
        Ok(())
    }
    const fn check_movement(&self, from: Position, to: Position, color: Color, piece: Piece) -> Result<(), IllegalMove> {
        if from.const_eq(to) { return Err(IllegalMove::NotMoving) }
        match self.piece_at(to) {
            Some(v) if v.color.const_eq(color) => return Err(IllegalMove::TargetOccupied),
            _ => {}
        }
        match piece.r#type {
            PieceType::Pawn => {
                if from.abs_dst_x(to) > 1 {
                    return Err(IllegalMove::PawnMovedSideways)
                }
                if from.abs_dst_x(to) == 1 {
                    let Some(target) = self.piece_at(to) else { return Err(IllegalMove::PawnMovedSideways) };
                    if target.color.const_eq(color) { return Err(IllegalMove::PawnMovedSideways) }
                    // Pawn would be taking the enemy piece
                }
                match color {
                    Color::White => {
                        if from.dst_y(to) != 1 && !(from.dst_y(to) == 2 && from.row() == 1 && from.dst_x(to) == 0) {
                            return Err(IllegalMove::PawnMovedTooMany)
                        }
                    }
                    Color::Black => {
                        if from.dst_y(to) != -1 && !(from.dst_y(to) == -2 && from.row() == 6 && from.dst_x(to) == 0) {
                            return Err(IllegalMove::PawnMovedTooMany)
                        }
                    }
                }
                if self.piece_at(to).is_some() && from.abs_dst_x(to) == 0 { return Err(IllegalMove::TargetOccupied) }
            }
            PieceType::Bishop => {
                if from.abs_dst_x(to) != from.abs_dst_y(to) {
                    return Err(IllegalMove::BishopNotMovingAlongDiagonal)
                }
                if let Err(e) = self.check_path(from, to) { return Err(e) }
            }
            PieceType::Knight => {
                if !matches!((from.abs_dst_x(to), from.abs_dst_y(to)), (1,2) | (2,1)) {
                    return Err(IllegalMove::InvalidKnightMovement)
                }
            }
            PieceType::Rook => {
                if (from.abs_dst_x(to) == 0) == (from.abs_dst_y(to) == 0) {
                    return Err(IllegalMove::RookNotMovingStraight)
                }
                if let Err(e) = self.check_path(from, to) { return Err(e) }
            }
            PieceType::Queen => {
                let x = from.abs_dst_x(to);
                let y = from.abs_dst_y(to);
                if !(x == y || (x == 0) || (y == 0)) {
                    return Err(IllegalMove::QueenNotMovingStraightOrDiagonal)
                }
                if let Err(e) = self.check_path(from, to) { return Err(e) }
            }
            PieceType::King => {
                if from.abs_dst_x(to) > 1 || from.abs_dst_y(to) > 1 {
                    return Err(IllegalMove::KingMovedTooMuch)
                }
            }
        }
        Ok(())
    }
    const fn check_path(&self, mut from: Position, to: Position) -> Result<(), IllegalMove> {
        let _ = from.step_towards(to);
        while !from.const_eq(to) {
            if self.piece_at(from).is_some() { return Err(IllegalMove::PieceInTheWay) }
            let _ = from.step_towards(to);
        }
        Ok(())
    }
    pub const fn clone(&self) -> Self {
        Self(self.0)
    }
    pub const fn in_check(&self, color: Color) -> bool {
        let mut idx = 0u8;
        while idx < 64 {
            // SAFETY: The check whether the index was valid is done in the loop condition ^^.
            let position = unsafe { Position::from_part_unchecked(idx) };
            idx += 1;
            let Some(piece) = *self.piece_at(position) else { continue; };
            if !matches!(piece.r#type, PieceType::King) { continue; }
            if !piece.color.const_eq(color) { continue; }
            if self.attacks_on(position, color.other()) > 0 {
                return true;
            }
        }
        false
    }
    pub const fn attacks_on(&self, position: Position, by: Color) -> u8 {
        let mut count = 0;
        let mut idx = 0u8;
        while idx < 64 {
            // SAFETY: The check whether the index was valid is done in the loop condition ^^.
            let current = unsafe { Position::from_part_unchecked(idx) };
            idx += 1;
            let Some(piece) = *self.piece_at(current) else { continue; };
            if !piece.color.const_eq(by) { continue; }
            // SAFETY: The check whether row & col are <8 was done in the while loop.
            if self.check_movement(current, position, by, piece).is_ok() {
                count += 1
            }
        }
        count
    }
    pub fn make_move(&mut self, from: Position, to: Position, color: Color, promotion_callback: impl Fn(u8) -> PieceType) -> Result<(), IllegalMove> {
        if let Err(e) = self.is_legal(from, to, color) { return Err(e) }
        self.commit_move(from, to);
        if let Some(col) = self.can_promote(color) {
            let new_type = promotion_callback(col);
            if new_type == PieceType::King || new_type == PieceType::Pawn {
                return Err(IllegalMove::InvalidPromotion)
            }
            self.piece_at_mut(to).as_mut().unwrap().r#type = promotion_callback(col);
        }
        Ok(())
    }
    pub const fn can_promote(&self, color: Color) -> Option<u8> {
        let mut i = 0;
        while i < 8 {
            macro_rules! is_pawn {
                ($color:ident($row:literal)) => {
                    {
                        if matches!(
                            self.piece_at(unsafe { Position::new_unchecked($row, i) }),
                            Some(Piece {
                                r#type: PieceType::Pawn,
                                color: Color::$color,
                                has_moved: _has_moved,
                            })
                        ) {
                            return Some(i)
                        }
                    }
                };
            }
            match color {
                Color::White => is_pawn!(White(7)),
                Color::Black => is_pawn!(Black(0)),
            }
            i += 1;
        }
        None
    }
    pub fn print(&self) {
        for index in 0..64 {
            let index = (0x38 - (index & 0x38)) | (index & 0x07);
            let position = unsafe { Position::from_part_unchecked(index) };
            if position.col() == 0 {
                println!("\n+----+----+----+----+----+----+----+----+");
                print!("|")
            }
            let field = self[position];
            match field {
                Some(v) => {
                    print!(" ");
                    match v.color {
                        Color::White => print!("w"),
                        Color::Black => print!("b"),
                    }
                    match v.r#type {
                        PieceType::Pawn => print!("P"),
                        PieceType::Bishop => print!("B"),
                        PieceType::Knight => print!("K"),
                        PieceType::Rook => print!("R"),
                        PieceType::Queen => print!("Q"),
                        PieceType::King => print!("K"),
                    }
                    print!(" ")
                },
                None => print!("    ")
            }
            print!("|");
        }
        println!("\n+----+----+----+----+----+----+----+----+");
    }
    pub const fn castle(&mut self, color: Color, long: bool) -> bool {
        let row_idx = match color { Color::White => 0u8, Color::Black => 7 };
        macro_rules! pos {($x:expr, $y:expr) => {unsafe { Position::new_unchecked($x, $y) }};}
        if long {
            if !self.can_castle_long(color) { return false; }
            self.commit_move(pos!(row_idx, 4), pos!(row_idx, 2));
            self.commit_move(pos!(row_idx, 0), pos!(row_idx, 3));
        } else {
            if !self.can_castle_short(color) { return false; }
            self.commit_move(pos!(row_idx, 4), pos!(row_idx, 6));
            self.commit_move(pos!(row_idx, 7), pos!(row_idx, 5));
        }
        true
    }
    pub const fn can_castle_long(&self, color: Color) -> bool {
        macro_rules! pos {
            ($x:expr, $y:expr) => {unsafe { Position::new_unchecked($x, $y) }};
        }
        let row_idx = match color { Color::White => 0u8, Color::Black => 7 };
        let Some(king) = self.piece_at(pos!(row_idx, 4)) else { return false };
        if king.has_moved || !matches!(king.r#type, PieceType::King) { return false };
        let Some(rook) = self.piece_at(pos!(row_idx, 0)) else { return false };
        if rook.has_moved || !matches!(rook.r#type, PieceType::Rook) { return false }
        let other_col = color.other();
        !(
            self.attacks_on(pos!(row_idx, 2), other_col) > 0 || self.piece_at(pos!(row_idx, 2)).is_some() ||
                self.attacks_on(pos!(row_idx, 3), other_col) > 0 || self.piece_at(pos!(row_idx, 3)).is_some() ||
                self.attacks_on(pos!(row_idx, 5), other_col) > 0
        )
    }
    pub const fn can_castle_short(&self, color: Color) -> bool {
        macro_rules! pos {
            ($x:expr, $y:expr) => {unsafe { Position::new_unchecked($x, $y) }};
        }
        let row_idx = match color { Color::White => 0u8, Color::Black => 7 };
        let Some(king) = self.piece_at(pos!(row_idx, 4)) else { return false };
        if king.has_moved || !matches!(king.r#type, PieceType::King) { return false; }
        let Some(rook) = self.piece_at(pos!(row_idx, 7)) else { return false };
        if rook.has_moved || !matches!(rook.r#type, PieceType::Rook) { return false; }
        let other_col = color.other();
        !(
            self.attacks_on(pos!(row_idx, 4), other_col) > 0 ||
                self.attacks_on(pos!(row_idx, 5), other_col) > 0 || self.piece_at(pos!(row_idx, 5)).is_some() ||
                self.attacks_on(pos!(row_idx, 6), other_col) > 0 || self.piece_at(pos!(row_idx, 6)).is_some()
        )
    }
    pub const fn total_points(&self) -> (f32, f32) {
        let mut points = (0.0, 0.0);
        let mut index = 0;
        while index < 64 {
            if let Some(f) = self.0[index] {
                match f.color {
                    Color::White => points.0 += f.r#type.points(),
                    Color::Black => points.1 += f.r#type.points(),
                }
            }
            index += 1;
        }
        points
    }
    pub fn all_legal_moves(&self, color: Color) -> (Vec<(Position, Position)>, bool, bool) {
        ((0..64).map(|source_index| (0..64).filter_map(move |target_index| {
            let (source, target) = unsafe {(
                Position::from_part_unchecked(source_index),
                Position::from_part_unchecked(target_index)
            )};
            self.is_legal(source, target, color).ok().map(|()| (source, target))
        })).flatten().collect(), self.can_castle_short(color), self.can_castle_long(color))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, thiserror::Error)]
pub enum IllegalMove {
    #[error("attempting to move non-existing piece")]
    SourceEmpty,
    #[error("the target is already occupied by a friendly piece")]
    TargetOccupied,
    #[error("must move")]
    NotMoving,

    #[error("pawns cannot move sideways")]
    PawnMovedSideways,
    #[error("pawns cannot move more than 1")]
    PawnMovedTooMany,

    #[error("bishops can only move along the diagonals")]
    BishopNotMovingAlongDiagonal,
    #[error("rooks can only move horizontally or vertically")]
    RookNotMovingStraight,
    #[error("The queen can only move horizontally, vertically or along the diagonals")]
    QueenNotMovingStraightOrDiagonal,

    #[error("there is a piece in the way")]
    PieceInTheWay,

    #[error("The knight can only move in an L-shape")]
    InvalidKnightMovement,

    #[error("The king can only move by 1 field")]
    KingMovedTooMuch,

    #[error("cannot move in a way that would end with the own king being in check")]
    InCheck,

    #[error("Cannot promote to Pawn or King.")]
    InvalidPromotion,
}