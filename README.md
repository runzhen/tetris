Requires the latest stable Rust and Node.js >= 18.12.

```
rustup target add wasm32-unknown-unknown
cargo install wasm-pack

wasm-pack build

cd www
npm install // one time
npm run dev  // http://localhost:8080
```

Run the tests in a headless browser:

```
wasm-pack test --headless --firefox
```


<div align="center">

  <h1><code>wasm_game_of_life</code></h1>

  <strong>Conway's Game of Life in Rust and WebAssembly</strong>

  <p>
    <a href="https://travis-ci.org/rustwasm/wasm_game_of_life"><img src="https://img.shields.io/azure-devops/build/rustwasm/gloo/6.svg?style=flat-square" alt="Build Status" /></a>
  </p>

  <h3>
    <a href="https://github.com/rustwasm/book/blob/master/CONTRIBUTING.md">Contributing</a>
    <span> | </span>
    <a href="https://discordapp.com/channels/442252698964721669/443151097398296587">Chat</a>
  </h3>

  <sub>Built with 🦀🕸 by <a href="https://rustwasm.github.io/">The Rust and WebAssembly Working Group</a></sub>
</div>

## About

This repository contains the complete code for the Rust and WebAssembly
tutorial. The tutorial builds increasingly featureful implementations of
[Conway's Game of Life][game-of-life].

### [Read the tutorial here!][tutorial]

[game-of-life]: https://en.wikipedia.org/wiki/Conway%27s_Game_of_Life
[tutorial]: https://rustwasm.github.io/book/game-of-life/introduction.html
