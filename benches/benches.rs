#![cfg(target_arch = "wasm32")]

use my_tetris::Game;
use wasm_bindgen_test::{wasm_bindgen_bench, Criterion};

#[wasm_bindgen_bench]
fn game_ticks(c: &mut Criterion) {
    let mut game = Game::new(30, 10);

    c.bench_function("game_ticks", |b| {
        b.iter(|| {
            if game.is_game_over() {
                game = Game::new(30, 10);
            }
            game.draw(1)
        });
    });
}
