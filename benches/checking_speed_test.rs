use std::hint::black_box;
use criterion::{criterion_group, criterion_main, Criterion};

fn criterion_benchmark(c: &mut Criterion) {
    let board = chess::board::Board::init();
    let (start, end) = unsafe {(
        chess::position::Position::new_unchecked(1,4),
        chess::position::Position::new_unchecked(3,4)
    )};
    let col = chess::piece::Color::White;
    c.bench_function("is-legal.legal.starting-position.e4", |b| b.iter(|| {
            let _ = black_box(board.is_legal(black_box(start), black_box(end), black_box(col)));
            black_box(board.clone());
        }
    ));
    c.bench_function("all-legal.starting-position", |b| b.iter(|| {
        let _ = black_box(board.all_legal_moves(black_box(col)));
    }));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);