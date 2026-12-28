import * as wasm from "my-tetris";
import { memory } from "my-tetris/my_tetris_bg.wasm";

const CELL_SIZE = 20;
const tetris_canvas = document.getElementById('tetris-canvas');
const dashboar_canvas = document.getElementById('dashboard');
const score = document.getElementById('score');
const pause_button = document.getElementById('pause');
const restart_button = document.getElementById('restart');
const game_over_message = document.getElementById('game-over');
const CELL_COL_NUM = 10;
const CELL_ROW_NUM = 30;

let game = wasm.Game.new(CELL_ROW_NUM, CELL_COL_NUM);

tetris_canvas.width = CELL_COL_NUM * (CELL_SIZE + 2) + 2;
tetris_canvas.height = CELL_ROW_NUM * (CELL_SIZE + 2) + 2;


// dashboard
dashboar_canvas.width = 4 * (CELL_SIZE + 2) + 2;
dashboar_canvas.height = 4 * (CELL_SIZE + 2) + 2;
const dashboard_ctx = dashboar_canvas.getContext('2d');

const hold_canvas = document.getElementById('hold');
hold_canvas.width = dashboar_canvas.width;
hold_canvas.height = dashboar_canvas.height;
const hold_ctx = hold_canvas.getContext('2d');

const ctx = tetris_canvas.getContext('2d');

const colors = {
  0: '#eeeeee',
  1: '#780737',
  2: '#d29708',
  3: '#125f03',
  4: '#5500CC',
  5: '#9b6928',
  6: '#1c7180',
  7: '#569f1b',
  8: '#9b6927',
}

const AudioContext = (
  window.AudioContext ||
  window.webkitAudioContext ||
  window.mozAudioContext ||
  window.oAudioContext ||
  window.msAudioContext
);

const music = {};

(() => {

  const url = './music.mp3';
  const context = new AudioContext();
  const req = new XMLHttpRequest();
  req.open('GET', url, true);
  req.responseType = 'arraybuffer';

  req.onload = () => {
    context.decodeAudioData(req.response, (buf) => { // 将拿到的audio解码转为buffer
      const getSource = () => { // 创建source源。
        const source = context.createBufferSource();
        source.buffer = buf;
        source.connect(context.destination);
        return source;
      };

      music.killStart = () => { // 游戏开始的音乐只播放一次
        music.start = () => { };
      };

      music.start = () => { // 游戏开始
        getSource().start(0, 3.7202, 3.6224);
      };

      music.clear = () => { // 消除方块
        getSource().start(0, 0, 0.7675);
      };

      music.fall = () => { // 立即下落
        getSource().start(0, 1.2558, 0.3546);
      };

      music.gameover = () => { // 游戏结束
        getSource().start(0, 8.1276, 1.1437);
      };

      music.rotate = () => { // 旋转
        getSource().start(0, 2.2471, 0.0807);
      };

      music.move = () => { // 移动
        getSource().start(0, 2.9088, 0.1437);
      };
    },
      (error) => {
        if (window.console && window.console.error) {
          window.console.error(`音频: ${url} 读取错误`, error);
          hasWebAudioAPI.data = false;
        }
      });
  };

  req.send();
})();

// arrow keys don't trigger keypress
document.addEventListener('keydown', (e) => {
  if (paused || game.is_game_over()) {
    return;
  }

  // leave browser shortcuts like Ctrl+W alone
  if (e.ctrlKey || e.metaKey || e.altKey) {
    return;
  }

  // don't scroll the page
  if (e.code.startsWith('Arrow')) {
    e.preventDefault();
  }

  switch (e.code) {
    case 'KeyA':
    case 'ArrowLeft':
      //console.log('Left');
      game.move_left();
      draw(0);
      music.move();
      break;
    case 'KeyD':
    case 'ArrowRight':
      game.move_right();
      //console.log('Right');
      draw(0);
      music.move();
      break;
    case 'KeyJ':
      //console.log('Up');
      game.rotate();
      draw(1);
      music.rotate();
      break;
    case 'KeyS':
    case 'ArrowDown':
      //console.log('Down');
      game.move_down();
      draw(1);
      break;
    case 'KeyW':
    case 'ArrowUp':
      //console.log('Down');
      game.drop();
      draw(1);
      music.fall();
      break;
    case 'KeyK':
      // don't keep swapping while the key is held down
      if (!e.repeat && game.hold()) {
        draw(0);
        music.move();
      }
      break;
    default:
      break;
  }
});

function draw_preview(preview_ctx, block) {
  preview_ctx.beginPath();
  preview_ctx.clearRect(0, 0, preview_ctx.canvas.width, preview_ctx.canvas.height);

  let coords = [];

  // 0 is empty, then I, J, L, O, S, T, Z
  switch (block) {
    case 0:
      break;
    case 1:
      coords = [1, 5, 9, 13];
      break;
    case 2:
      coords = [1, 2, 6, 10];
      break;
    case 3:
      coords = [1, 5, 9, 10];
      break;
    case 4:
      coords = [5, 6, 9, 10];
      break;
    case 5:
      coords = [5, 6, 8, 9];
      break;
    case 6:
      coords = [4, 5, 6, 9];
      break;
    case 7:
      coords = [4, 5, 9, 10];
      break;
    default:
      console.log("wrong block, ", block);
      break;
  }

  for (let row = 0; row < 4; row++) {
    for (let col = 0; col < 4; col++) {
      const idx = row * 4 + col;

      let found = false;
      for (let i = 0; i < 4; i++) {
        if (idx == coords[i]) {
          found = true;
        }
      }

      if (found) {
        preview_ctx.fillStyle = colors[3];
      } else {
        preview_ctx.fillStyle = colors[0] || '#0000000';
      }

      preview_ctx.fillRect(
        col * (CELL_SIZE + 2) + 2,
        row * (CELL_SIZE + 2) + 2,
        CELL_SIZE,
        CELL_SIZE
      );
    }
  }

  preview_ctx.stroke();
}

function draw(step) {
  const screenPtr = game.draw(step);
  const screen = new Uint8Array(memory.buffer, screenPtr, CELL_COL_NUM * CELL_ROW_NUM);

  ctx.beginPath();

  ctx.clearRect(0, 0, tetris_canvas.width, tetris_canvas.height);

  for (let row = 0; row < CELL_ROW_NUM; row++) {
    for (let col = 0; col < CELL_COL_NUM; col++) {
      const idx = row * CELL_COL_NUM + col;

      ctx.fillStyle = colors[screen[idx]] || '#0000000';
      ctx.fillRect(
        col * (CELL_SIZE + 2) + 2,
        row * (CELL_SIZE + 2) + 2,
        CELL_SIZE,
        CELL_SIZE
      );
    }
  }

  ctx.stroke();

  draw_preview(dashboard_ctx, game.next_block());
  draw_preview(hold_ctx, game.hold_block());


  // play clean audio
  const cleanUp = game.play_clean_audio();

  if (cleanUp != 0) {
    music.clear();
    game.reset_play_clean_audio();
  }

  score.innerText = game.get_score();

  if (game.is_game_over()) {
    game_over_message.hidden = false;
    pause_button.disabled = true;
    // the sounds may not be loaded
    if (music.gameover) {
      music.gameover();
    }
  }
}

const tick_delay = 1000;
let last_tick = null;
let paused = false;

function set_paused(value) {
  paused = value;
  pause_button.innerText = paused ? 'Start' : 'Pause';
  // restart the delay, so the block doesn't fall right after resuming
  last_tick = null;
}

pause_button.addEventListener('click', () => set_paused(!paused));

restart_button.addEventListener('click', () => {
  game.free();
  game = wasm.Game.new(CELL_ROW_NUM, CELL_COL_NUM);
  game_over_message.hidden = true;
  pause_button.disabled = false;
  set_paused(false);
  draw(0);
});

function tick(timestamp) {
  if (!last_tick) {
    last_tick = timestamp;
  }

  let progress = timestamp - last_tick;
  if (!paused && !game.is_game_over() && progress > tick_delay) {
    last_tick = timestamp;
    draw(1);
  }

  //draw();
  requestAnimationFrame(tick);
}

requestAnimationFrame(tick);