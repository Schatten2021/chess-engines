use std::sync::atomic::AtomicUsize;
use chess::board::Board;
use chess::piece::{Color, PieceType};
use crate::ChosenMove;
pub struct Bot {
    max_depth: usize,
}
static COUNTER: AtomicUsize = AtomicUsize::new(0);
impl crate::Bot for Bot {
    fn init() -> Self {
        Self { max_depth: 2 }
    }
    fn choose_move(&self, board: &Board, color: Color) -> ChosenMove {
        COUNTER.store(0, std::sync::atomic::Ordering::Relaxed);
        let (legal_moves, can_short_castle, can_long_castle) = board.all_legal_moves(color);
        let ((best_from, best_to), mut score) = legal_moves.into_iter().map(|(from, to)| {
            let mut cloned = board.clone();
            cloned.make_move(from, to, color, |_| PieceType::Queen).expect("all_legal_moves returned illegal move");
            ((from, to), self.evaluate(cloned, color, 0))
        }).max_by(|(_, a), (_, b) | a.total_cmp(b))
            .expect("no legal moves");
        let mut best_move = ChosenMove::<fn(u8) -> PieceType>::Normal(best_from, best_to, |_| PieceType::Queen);
        if can_short_castle {
            let mut cloned = board.clone();
            cloned.castle(color, false);
            let castle_score = self.evaluate(cloned, color, 0);
            if score < castle_score {
                score = castle_score;
                best_move = ChosenMove::ShortCastle;
            }
        }
        if can_long_castle {
            let mut cloned = board.clone();
            cloned.castle(color, true);
            let castle_score = self.evaluate(cloned, color, 0);
            if score < castle_score {
                best_move = ChosenMove::ShortCastle;
            }
        }
        println!("evaluated {} positions", COUNTER.load(std::sync::atomic::Ordering::Relaxed));
        best_move
    }
}
impl Bot {
    fn evaluate(&self, board: Board, color: Color, current_depth: usize) -> f32 {
        COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if current_depth == self.max_depth {
            let (white_points, black_points) = board.total_points();
            match color {
                Color::White => white_points - black_points,
                Color::Black => black_points - white_points,
            }
        } else {
            let (legal_moves, can_short_castle, can_long_castle) = board.all_legal_moves(color);
            let mut score = legal_moves.into_iter().map(|(from, to)| {
                let mut cloned = board.clone();
                cloned.make_move(from, to, color, |_| PieceType::Queen).expect("all_legal_moves returned illegal move");
                -self.evaluate(cloned, color, current_depth+1)
            }).max_by(|a, b| a.total_cmp(b))
                .expect("no legal moves");
            if can_short_castle {
                let mut cloned = board.clone();
                cloned.castle(color, false);
                let castle_score = -self.evaluate(cloned, color, current_depth+1);
                if score < castle_score {
                    score = castle_score;
                }
            }
            if can_long_castle {
                let mut cloned = board.clone();
                cloned.castle(color, true);
                let castle_score = -self.evaluate(cloned, color, current_depth+1);
                if score < castle_score {
                    score = castle_score
                }
            }
            score
        }
    }
}