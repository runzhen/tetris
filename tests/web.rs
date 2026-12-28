//! Test suite for the Web and headless browsers.

#![cfg(target_arch = "wasm32")]

use my_tetris::Game;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

const ROWS: usize = 30;
const COLS: usize = 10;

// `draw` returns a pointer to the screen buffer owned by `game`.
fn screen(game: &mut Game, delta: i32) -> Vec<u8> {
    let ptr = game.draw(delta);
    unsafe { std::slice::from_raw_parts(ptr, ROWS * COLS) }.to_vec()
}

fn filled(cells: &[u8]) -> usize {
    cells.iter().filter(|&&c| c != 0).count()
}

#[wasm_bindgen_test]
fn new_game_draws_one_block() {
    let mut game = Game::new(ROWS, COLS);

    assert_eq!(filled(&screen(&mut game, 0)), 4);
    assert!((1..=7).contains(&game.next_block()));
    assert_eq!(game.get_score(), 0);
}

#[wasm_bindgen_test]
fn tick_moves_block_down_one_row() {
    let mut game = Game::new(ROWS, COLS);

    let before = screen(&mut game, 1);
    let after = screen(&mut game, 0);

    assert_eq!(after[COLS..], before[..(ROWS - 1) * COLS]);
}

#[wasm_bindgen_test]
fn dropped_block_settles_and_next_block_spawns() {
    let mut game = Game::new(ROWS, COLS);
    let next = game.next_block();

    game.drop();
    let cells = screen(&mut game, 0);

    assert_eq!(filled(&cells[(ROWS - 4) * COLS..]), 4);
    let spawned: Vec<u8> = cells[..4 * COLS].iter().copied().filter(|&c| c != 0).collect();
    assert_eq!(spawned, [next; 4]);
}

#[wasm_bindgen_test]
fn rotating_at_the_top_stays_on_the_board() {
    // Blocks are random, so play enough games to cover every shape.
    for _ in 0..200 {
        let mut game = Game::new(ROWS, COLS);
        for _ in 0..4 {
            game.rotate();
            assert_eq!(filled(&screen(&mut game, 0)), 4);
        }
    }
}

#[wasm_bindgen_test]
fn game_stops_when_the_stack_reaches_the_top() {
    // Blocks are random, so play enough games to cover the different endings.
    for _ in 0..200 {
        let mut game = Game::new(ROWS, COLS);
        game.drop();
        assert!(!game.is_game_over());

        // Every block lands in the same columns, so each one raises the stack.
        for _ in 0..ROWS {
            game.drop();
        }
        assert!(game.is_game_over());

        let next = game.next_block();
        let board = screen(&mut game, 0);
        assert_eq!(filled(&board) % 4, 0);

        game.move_left();
        game.move_right();
        game.rotate();
        assert!(!game.hold());
        game.drop();
        assert_eq!(screen(&mut game, 1), board);
        assert_eq!(game.next_block(), next);
    }
}

// (row, col) of the top left corner of the filled cells
fn top_left(cells: &[u8]) -> (usize, usize) {
    let used = || (0..cells.len()).filter(|&i| cells[i] != 0);
    (used().map(|i| i / COLS).min().unwrap(), used().map(|i| i % COLS).min().unwrap())
}

#[wasm_bindgen_test]
fn hold_swaps_blocks_at_the_current_position() {
    let mut game = Game::new(ROWS, COLS);
    game.move_down(5);
    game.move_right();
    let first = screen(&mut game, 0);
    let first_id = *first.iter().find(|&&c| c != 0).unwrap();
    let second_id = game.next_block();
    assert_eq!(game.hold_block(), 0);

    assert!(game.hold());
    assert_eq!(game.hold_block(), first_id);
    let second = screen(&mut game, 0);
    assert_eq!(second.iter().filter(|&&c| c == second_id).count(), 4);
    assert_eq!(top_left(&second), top_left(&first));

    // only one swap is allowed until the block settles
    assert!(!game.hold());
    assert_eq!(game.hold_block(), first_id);
    assert_eq!(screen(&mut game, 0), second);

    let third_id = game.next_block();
    game.drop();
    game.move_down(5);
    let next = game.next_block();
    assert!(game.hold());
    assert_eq!(game.hold_block(), third_id);
    assert_eq!(game.next_block(), next);
    let falling = screen(&mut game, 0)[..20 * COLS].to_vec();
    assert_eq!(falling.iter().filter(|&&c| c == first_id).count(), 4);
}

#[wasm_bindgen_test]
fn hold_works_next_to_the_walls_and_the_floor() {
    // Blocks are random, so play enough games to cover every pair of shapes.
    for i in 0..1000 {
        let mut game = Game::new(ROWS, COLS);
        if i % 2 == 0 {
            game.rotate();
        }
        for _ in 0..COLS {
            if i % 4 < 2 {
                game.move_right();
            } else {
                game.move_left();
            }
        }
        // stop on the last row, before the block settles
        while screen(&mut game, 0)[(ROWS - 1) * COLS..].iter().all(|&c| c == 0) {
            game.move_down(1);
        }

        assert!(game.hold());
        assert_eq!(filled(&screen(&mut game, 0)), 4);
    }
}

#[wasm_bindgen_test]
fn held_block_never_overlaps_the_stack() {
    for _ in 0..200 {
        let mut game = Game::new(ROWS, COLS);
        // swap at different heights, including right on top of the stack
        for depth in (0..ROWS).cycle().step_by(7) {
            for _ in 0..depth {
                if !game.move_down(1) {
                    break;
                }
            }
            game.hold();
            assert_eq!(filled(&screen(&mut game, 0)) % 4, 0);
            game.drop();
            if game.is_game_over() {
                break;
            }
        }
    }
}
