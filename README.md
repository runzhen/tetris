# My Tetris (俄罗斯方块)

A [Tetris game](https://en.wikipedia.org/wiki/Tetris) for the browser, written in Rust and compiled to WebAssembly.

The game logic (blocks, movement, rotation, line clearing and scoring) lives in
Rust. A small JavaScript frontend draws the board on a `<canvas>`, handles the
keyboard and plays the sound effects.

## Controls

| Key | Action |
| --- | --- |
| `A` or `←` | Move left |
| `D` or `→` | Move right |
| `S` or `↓` | Move down one row |
| `W` or `↑` | Drop to the bottom |
| `J` | Rotate |
| `K` | Hold the current block, or swap it with the held one |

The game starts as soon as the page opens. Use the **Pause** / **Start** button to
pause and resume, and **Restart** to clear the board and score.

The board is 10 columns by 30 rows, and blocks fall one row per second. The next
block and the held block are shown beside the board. A
swapped-in block takes the position of the current one. You can swap only once until
the block lands.

## Scoring

| Lines cleared at once | Points |
| --- | --- |
| 1 | 10 |
| 2 | 40 |
| 3 | 90 |
| 4 | 160 |

The game ends when the stack reaches the top of the board. Click **Restart** to
start a new game.

## Build and run

Requires the latest stable Rust and Node.js >= 18.12.

Install the tools (one time):

```
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

Compile the Rust code to WebAssembly. This generates the `pkg/` directory, which
the frontend depends on, so run it before `npm install`:

```
wasm-pack build
```

Start the frontend:

```
cd www
npm install   # one time
npm run dev
```

Then open <http://localhost:8080>.

To generate static files in `www/dist/` instead, run `npm run build` in `www/`.

## Tests

Run the tests in a headless browser (requires Firefox):

```
wasm-pack test --headless --firefox
```

## Deployment

Every push to `main` builds the game and publishes it to GitHub Pages, using
[pages.yml](.github/workflows/pages.yml).

## Project layout

```
src/lib.rs             Game logic, exported to JavaScript as `Game`
tests/web.rs           Browser tests
benches/benches.rs     Benchmark for a game tick
www/index.js           Rendering, keyboard input and sound
www/index.html         Page layout
www/webpack.config.js  Frontend bundling
```

## How it works

`Game` keeps the board in Rust. On every tick, JavaScript calls `game.draw(1)`,
which writes one color code per cell into a buffer, moves the current block down
a row and returns a pointer to the buffer. JavaScript reads the buffer directly
from WebAssembly memory and paints it on the canvas.

## Credits

- Block rotation is adapted from [xuu/wasm-tetris](https://github.com/xuu/wasm-tetris).
- The project started from the [Rust and WebAssembly tutorial](https://rustwasm.github.io/book/game-of-life/introduction.html).

## License

Licensed under either the [Apache License 2.0](LICENSE_APACHE) or the
[MIT license](LICENSE_MIT), at your option.
