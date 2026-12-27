extern crate cfg_if;
extern crate js_sys;
extern crate wasm_bindgen;
extern crate web_sys;

mod utils;

use js_sys::Math;
use wasm_bindgen::prelude::*;

// A macro to provide `println!(..)`-style syntax for `console.log` logging.
macro_rules! log {
    ( $( $t:tt )* ) => {
        web_sys::console::log_1(&format!( $( $t )* ).into());
    }
}

// the Tetris Game struct
//     Y
//   |-------------
// X |
//   | 
//   |
//   |

#[wasm_bindgen]
pub struct Game {
    screen: [u8; 10 * 30],
    cols: usize,
    rows: usize,
    matrix: Vec<Vec<Cell>>,
    current: Block,
    next: Block,

    play_clean_audio: u8,
    game_over: bool,
    score: u32,
}

// each
#[wasm_bindgen]
#[derive(Debug, Clone)]
struct Cell {
    fill: bool,
    color_code: u8,
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum BlockTypes {
    I = 1,
    J,
    L,
    O,
    S,
    T,
    Z,
}

use self::BlockTypes::*;

// (x, y)
type Coords = [(i32, i32); 4];

#[derive(Debug, Copy, Clone)]
struct Block {
    t: BlockTypes,
    coords: Coords,
    color_code: u8,
}

impl Block {
    fn random(x0: i32) -> Block {
        let r = Math::floor(Math::random() * 7.0) as usize;
        let t = [I, J, L, O, S, T, Z][r];
        let coords = match t {
            I => [(x0, 4), (x0, 3), (x0, 2), (x0, 1)],
            J => [(x0 + 1, 3), (x0 + 1, 2), (x0 + 1, 1), (x0, 1)],
            L => [(x0, 3), (x0, 2), (x0, 1), (x0 + 1, 1)],
            O => [(x0, 2), (x0 + 1, 2), (x0, 1), (x0 + 1, 1)],
            S => [(x0 + 2, 2), (x0 + 1, 2), (x0 + 1, 1), (x0, 1)],
            T => [(x0, 2), (x0 + 1, 2), (x0 + 2, 2), (x0 + 1, 1)],
            Z => [(x0, 2), (x0 + 1, 2), (x0 + 1, 1), (x0 + 2, 1)],
        };
        let color_code = (r + 1) as u8;
        Block {
            t,
            coords,
            color_code,
        }
    }
}

#[wasm_bindgen]
impl Game {
    pub fn new(rows: usize, cols: usize) -> Game {
        //set_panic_hook()

        Game {
            screen: [0; 300],
            cols: cols,
            rows: rows,
            matrix: vec![
                vec![
                    Cell {
                        fill: false,
                        color_code: 0
                    };
                    cols
                ];
                rows
            ],
            current: Block::random(0),
            next: Block::random(0),

            play_clean_audio: 0,
            game_over: false,
            score: 0,
        }
    }

    // move the block down
    pub fn move_down(&mut self, delta: i32) -> bool {
        if self.game_over {
            return false;
        }

        let mut new_coords = self.current.coords.clone();
        for c in new_coords.iter_mut() {
            c.0 += delta;
        }

        if self.can_move(&new_coords) {
            self.current.coords = new_coords;
        } else {
            // if can't move down to the next, test if it can fill in
            self.fill_in();
            return false;
        }

        return true;
    }

    // move the block to left
    pub fn move_left(&mut self) -> bool {
        if self.game_over {
            return false;
        }

        let mut new_coords = self.current.coords.clone();
        for c in new_coords.iter_mut() {
            c.1 -= 1;
        }

        if self.can_move(&new_coords) {
            self.current.coords = new_coords;
        } else {
            self.fill_in();
        }

        return true;
    }

    // move the block to right
    pub fn move_right(&mut self) -> bool {
        if self.game_over {
            return false;
        }

        let mut new_coords = self.current.coords.clone();
        for c in new_coords.iter_mut() {
            c.1 += 1;
        }

        if self.can_move(&new_coords) {
            self.current.coords = new_coords;
        } else {
            self.fill_in();
        }

        return true;
    }

    fn can_move(&self, new_coords: &Coords) -> bool {
        for c in new_coords.iter() {
            // can't move to left or right
            if c.1 < 0 || c.1 > self.cols as i32 - 1 {
                return false;
            }

            // block above the top or at the bottom
            if c.0 < 0 || c.0 > self.rows as i32 - 1 {
                return false;
            }

            // the block has already been filled
            if self.matrix[c.0 as usize][c.1 as usize].fill {
                return false;
            }
        }

        return true;
    }

    // fill the block at current position
    fn fill_in(&mut self) {
        let curr = self.current.coords.clone();
        let mut fill_it = false;

        for c in curr.iter() {
            let x = c.0 as usize + 1;

            // the Cell under current Block already been taken
            if x >= self.rows || self.matrix[x][c.1 as usize].fill {
                fill_it = true;
            }
        }

        if fill_it == true {
            for c in curr.iter() {
                self.matrix[c.0 as usize][c.1 as usize].fill = true;
                self.matrix[c.0 as usize][c.1 as usize].color_code = self.current.color_code;
            }

            self.clean_up_lines();

            // the stack reached the top, or left no room for the next block
            if self.matrix[0].iter().any(|c| c.fill) || !self.can_move(&self.next.coords) {
                self.game_over = true;
                return;
            }

            self.current = self.next;
            self.next = Block::random(0);
        }
    }

    // copy from https://github.com/xuu/wasm-tetris.git
    pub fn rotate(&mut self) {
        if self.game_over {
            return;
        }

        for dx in [0, -1, 1, -2, 2].iter() {
            let mut new_coords = self.current.coords.clone();
            // rotate origin
            let (mut x0, y0) = new_coords[1];
            x0 += dx;
            // rotate 90 degree
            // https://en.wikipedia.org/wiki/Rotation_of_axes
            for c in new_coords.iter_mut() {
                c.0 += dx;
                *c = (x0 + y0 - c.1, y0 + c.0 - x0);
            }
            if self.can_move(&new_coords) {
                self.current.coords = new_coords;
                break;
            }
        }
    }

    pub fn drop(&mut self) {
        while self.move_down(1) {}
    }

    fn do_clean_up(&mut self, r: usize) {
        let mut line_is_full = false;

        // https://stackoverflow.com/questions/25170091/how-to-make-a-reverse-ordered-for-loop
        for i in (0..=r).rev() {
            line_is_full = true;

            for j in 0..self.cols {
                if self.matrix[i][j].fill == false {
                    line_is_full = false;
                }
            }

            if line_is_full && i > 0 {
                for idx in (1..=i).rev() {
                    for j in 0..self.cols {
                        self.matrix[idx][j].fill = self.matrix[idx - 1][j].fill;
                        self.matrix[idx][j].color_code = self.matrix[idx - 1][j].color_code;

                        self.matrix[idx - 1][j].fill = false;
                        self.matrix[idx - 1][j].color_code = 0;
                    }
                }

                self.play_clean_audio += 1;

                // in the case where there are two line can be cleaned
                self.do_clean_up(i);
            }
        }
    }

    pub fn clean_up_lines(&mut self) {
        // split the clean_up_lines() and do_clean_up()
        // for the case where more than two line can be cleaned.
        self.do_clean_up(self.rows - 1);

         // more lines are cleaned, more score
         match self.play_clean_audio {
            1 => self.score += 10,
            2 => self.score += (2 * 20),
            3 => self.score += (3 * 30),
            4 => self.score += (4 * 40),
            _ => self.score += 0,
        }
    }

    pub fn play_clean_audio(&self) -> u8 {
        return self.play_clean_audio;
    }

    pub fn reset_play_clean_audio(&mut self) {
        self.play_clean_audio = 0;
    }

    fn render(&mut self) {
        for row in 0..self.rows {
            for col in 0..self.cols {
                self.screen[row * self.cols + col] = self.matrix[row][col].color_code.clone();
            }
        }

        // once the game is over, the last block is already part of the matrix
        if self.game_over {
            return;
        }

        for (x, y) in self.current.coords.iter() {
            let idx = (*x as usize * self.cols + *y as usize) as usize;
            self.screen[idx] = self.current.color_code;
        }
    }

    pub fn draw(&mut self, delta: i32) -> *const u8 {
        self.render();

        self.move_down(delta);

        // nothing is drawn after the game ends, so show the final board now
        if self.game_over {
            self.render();
        }

        self.screen.as_ptr()
    }

    pub fn is_game_over(&self) -> bool {
        return self.game_over;
    }

    // return next block id, start from 1
    pub fn next_block(&self) -> u8 {
        return self.next.t as u8;
    }

    pub fn get_score(&self) -> u32 {
        return self.score;
    }
}
