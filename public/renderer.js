// Task 6 (Peran 1 - branch `abhidal`):
// 960x540 2.5D Pixel-Art HD Renderer bergaya Sephiria / Indie Modern:
// - Seamless 128x128 (4x4 tile) coherent biome sheets (tanpa garis kotak-kotak terputus)
// - Autotile tebing/dinding 2.5D + transisi tepi bioma + hiasan dinding (banner/obor)
// - Dekorasi lantai deterministik (rumput beku, lumut, tumpukan salju, rune lantai)
// - Sistem partikel 60 FPS (percikan hit/parry, jejak es kapak, bara api W, debu langkah, serpihan peti/kristal)
// - Animasi ayunan senjata 360 deg, hit-flash siluet putih, telegraph lantai, & vignette atmosferik

export const TILE = 16;
export const SCALE = 2;
export const VIEW_W = 960;
export const VIEW_H = 540;
export const LOGICAL_W = VIEW_W / SCALE; // 480 world px
export const LOGICAL_H = VIEW_H / SCALE; // 270 world px
const STAGE_COLS = 60;
const HD_TILE = TILE * SCALE; // 32px native
const SHEET_PX = HD_TILE * 4; // 128x128 seamless 4x4 tile sheet

const SPRITE_FILES = {
  kratos_idle: 'kratos_idle.png',
  kratos_walk: 'kratos_walk.png',
  kratos_dash: 'kratos_dash.png',
  leviathan_axe: 'leviathan_axe.png',
  guardian_shield: 'guardian_shield.png',
  blades_chaos: 'blades_chaos.png',
  jormungandr: 'jormungandr.png',
  draugr: 'draugr.png',
  wisp: 'wisp.png',
  valkyrie_boss: 'valkyrie_boss.png',
  troll_boss: 'troll_boss.png',
  ancient_boss: 'ancient_boss.png',
  dark_elf_boss: 'dark_elf_boss.png',
  frost_pine: 'frost_pine.png',
  ice_crystal: 'ice_crystal.png',
  blue_torch: 'blue_torch.png',
  crate: 'crate.png',
  gjallarhorn: 'gjallarhorn.png',
  rune_stone: 'rune_stone.png',
  bifrost_altar: 'bifrost_altar.png',
  pillar_intact: 'pillar_intact.png',
  pillar_cracked: 'pillar_cracked.png',
  brazier: 'brazier.png',
  rune_gear: 'rune_gear.png',
  hel_bramble: 'hel_bramble.png',
  nornir_chest: 'nornir_chest.png',
  // New high-detail biome boundary landmarks, Einherjar warrior, & biome-pure breakables
  pine_cluster_large: 'pine_cluster_large.png',
  glacier_outcrop_large: 'glacier_outcrop_large.png',
  moss_cliff_large: 'moss_cliff_large.png',
  moss_boulder: 'moss_boulder.png',
  astral_monolith_large: 'astral_monolith_large.png',
  valhalla_pillar_large: 'valhalla_pillar_large.png',
  einherjar: 'einherjar.png',
  astral_urn: 'astral_urn.png',
  valhalla_urn: 'valhalla_urn.png',
  // Rich painted 128x128 ground sheets & 128x64 2-tile-tall 2.5D cliff facades
  tile_snow: 'tile_snow.png',
  tile_moss_stone: 'tile_moss_stone.png',
  tile_bifrost_stone: 'tile_bifrost_stone.png',
  tile_valhalla_stone: 'tile_valhalla_stone.png',
  cliff_helheim: 'cliff_helheim.png',
  cliff_lake: 'cliff_lake.png',
  cliff_bifrost: 'cliff_bifrost.png',
  cliff_valhalla: 'cliff_valhalla.png',
};

export class ArenaRenderer {
  constructor(canvas, spriteBase = './sprites', options = {}) {
    this.canvas = canvas;
    this.canvas.width = VIEW_W;
    this.canvas.height = VIEW_H;
    this.ctx = canvas.getContext('2d');
    this.ctx.imageSmoothingEnabled = false;

    this.cols = 240;
    this.rows = 44;
    this.tiles = null;
    this.cameraX = 0;
    this.cameraY = 0;
    this.dashTrail = [];
    this.lastDashSample = 0;

    // 60 FPS Client Particle, Decal, & Death Animation Pools
    this.particles = [];
    this.decals = [];
    this.deathAnims = [];
    this.prevEnemiesMap = new Map();
    this.floatAges = new Map();
    this.lastStepPuff = 0;
    this.lastAxeTrail = 0;
    this.lastAxeDecal = 0;
    this.prevSlashId = null;
    this.prevBrokenProps = new Set();
    this.prevHpMap = new Map();
    this.lastParryBurst = 0;
    this.prevConeActive = false;
    this.transitionBanner = null; // { stage, born }

    // Offscreen Ambient Darkness + Lightmap Buffer (logical 480x270)
    this.lightCanvas = document.createElement('canvas');
    this.lightCanvas.width = LOGICAL_W;
    this.lightCanvas.height = LOGICAL_H;
    this.lightCtx = this.lightCanvas.getContext('2d');

    // Orbiting fireflies / frost spirits for a living world
    this.wisps = Array.from({ length: 24 }, (_, i) => ({
      bx: (i * 157 + 40) % (this.cols * TILE),
      by: (i * 89 + 96) % (this.rows * TILE),
      phase: i * 1.3,
      col: i % 2 === 0 ? '#7dd3fc' : '#fde047',
    }));

    // Reusable 128x128 scratch buffer for pure-white hit-flash silhouettes
    this.flashCanvas = document.createElement('canvas');
    this.flashCanvas.width = 128;
    this.flashCanvas.height = 128;
    this.flashCtx = this.flashCanvas.getContext('2d');
    this.flashCtx.imageSmoothingEnabled = false;

    // Seamless 128x128 biome sheets + pre-baked pixel-art prop sprites
    this.sheets = this.buildSeamlessSheets();
    this.propSprites = this.buildPropSprites();

    const spritesBust = options?.cacheBust ? `?v=${options.cacheBust}` : '';
    this.sprites = {};
    for (const [key, file] of Object.entries(SPRITE_FILES)) {
      const img = new Image();
      img.src = `${spriteBase}/${file}${spritesBust}`;
      this.sprites[key] = img;
    }

    this.stars = Array.from({ length: 100 }, (_, i) => ({
      x: (i * 97) % VIEW_W,
      y: (i * 53) % VIEW_H,
      r: i % 4 === 0 ? 2 : 1,
      twinkle: i * 0.7,
    }));
    this.ambient = Array.from({ length: 72 }, (_, i) => ({
      seed: i * 71.3,
      speed: 22 + (i % 5) * 9,
      size: i % 3 === 0 ? 2 : 1.5,
    }));
  }

  hash2(c, r) {
    const n = (c * 374761393 + r * 668265263) ^ 0x5bf03635;
    return ((n ^ (n >>> 13)) >>> 0) % 100;
  }

  makeSheet(drawFn) {
    const c = document.createElement('canvas');
    c.width = SHEET_PX;
    c.height = SHEET_PX;
    const g = c.getContext('2d');
    g.imageSmoothingEnabled = false;
    // Helper that wraps rectangles across the 128x128 boundary for 100% seamless tiling
    const wrapRect = (x, y, w, h, col) => {
      g.fillStyle = col;
      for (const ox of [-SHEET_PX, 0, SHEET_PX]) {
        for (const oy of [-SHEET_PX, 0, SHEET_PX]) {
          const rx = x + ox, ry = y + oy;
          if (rx + w > 0 && rx < SHEET_PX && ry + h > 0 && ry < SHEET_PX) {
            g.fillRect(rx, ry, w, h);
          }
        }
      }
    };
    drawFn(g, wrapRect);
    return c;
  }

  buildSeamlessSheets() {
    // 1. Helheim Snow (soft sweeping snowdrifts, cool shadows, pebbles)
    const snow = this.makeSheet((g, wrap) => {
      g.fillStyle = '#c4d5e7';
      g.fillRect(0, 0, SHEET_PX, SHEET_PX);
      const drifts = [
        [10, 12, 34, 14, '#d1e1f0'], [58, 44, 42, 16, '#d1e1f0'], [96, 94, 38, 14, '#d1e1f0'],
        [24, 78, 36, 12, '#b6c9de'], [76, 18, 28, 12, '#b6c9de'], [4, 108, 26, 10, '#b6c9de'],
        [16, 15, 18, 5, '#e2edf7'], [66, 48, 22, 6, '#e2edf7'], [102, 98, 16, 5, '#e2edf7'],
      ];
      for (const [x, y, w, h, col] of drifts) wrap(x, y, w, h, col);
      for (let i = 0; i < 14; i++) {
        const x = (i * 37 + 11) % SHEET_PX;
        const y = (i * 53 + 7) % SHEET_PX;
        wrap(x, y, 2, 2, i % 3 === 0 ? '#8fa6bf' : '#eef6fd');
      }
    });

    // 2. Helheim Ice (glacial blue sheets + connected diagonal fractures)
    const ice = this.makeSheet((g, wrap) => {
      g.fillStyle = '#4e8cb5';
      g.fillRect(0, 0, SHEET_PX, SHEET_PX);
      wrap(8, 10, 48, 26, '#5c9bc4');
      wrap(72, 68, 52, 30, '#5c9bc4');
      wrap(34, 92, 40, 22, '#437da3');
      // Connected diagonal ice cracks
      for (let i = 0; i < 32; i++) {
        wrap(12 + i * 2, 14 + i, 3, 2, 'rgba(224,242,254,0.36)');
        wrap(90 - i, 40 + i * 2, 2, 2, 'rgba(224,242,254,0.28)');
        wrap(40 + i, 96 - Math.floor(i * 0.5), 2, 1, 'rgba(12,42,68,0.28)');
      }
    });

    // 3. Lake of Nine Wet Stone & Moss (large organic flagstones wrapping seamlessly)
    const mossStone = this.makeSheet((g, wrap) => {
      g.fillStyle = '#2c3833'; // mortar base
      g.fillRect(0, 0, SHEET_PX, SHEET_PX);
      const slabs = [
        [2, 2, 36, 28, '#46564f'], [40, 2, 44, 26, '#4d5e57'], [86, 2, 40, 30, '#415049'],
        [14, 32, 46, 30, '#4b5c54'], [62, 30, 38, 32, '#43524b'], [102, 34, 24, 28, '#4d5e57'],
        [2, 64, 34, 30, '#43524b'], [38, 64, 48, 28, '#4d5e57'], [88, 64, 38, 30, '#46564f'],
        [10, 96, 44, 30, '#46564f'], [56, 94, 42, 32, '#415049'], [100, 96, 26, 30, '#4b5c54'],
      ];
      for (const [x, y, w, h, col] of slabs) {
        wrap(x, y, w, h, col);
        wrap(x + 1, y + 1, w - 2, 2, 'rgba(255,255,255,0.06)');
      }
      // Lush moss clusters along slab joints
      const moss = [[34, 26, 12, 8], [82, 58, 14, 9], [16, 90, 12, 7], [96, 118, 14, 8]];
      for (const [x, y, w, h] of moss) {
        wrap(x, y, w, h, '#527a54');
        wrap(x + 2, y + 2, w - 5, h - 4, '#6a9668');
      }
    });

    // 4. Wooden Pier Planks (continuous horizontal boards + staggered joints + nails)
    const pier = this.makeSheet((g, wrap) => {
      g.fillStyle = '#332113';
      g.fillRect(0, 0, SHEET_PX, SHEET_PX);
      for (let row = 0; row < 8; row++) {
        const y = row * 16;
        const base = row % 2 === 0 ? '#63442b' : '#583b24';
        wrap(0, y + 1, SHEET_PX, 14, base);
        wrap(0, y + 2, SHEET_PX, 2, '#735034');
        // Wood grain
        wrap((row * 29) % 100, y + 7, 26, 1, '#4a311e');
        wrap((row * 53 + 40) % 100, y + 11, 18, 1, '#4a311e');
        // Staggered plank seam & iron nails
        const joint = (row * 43 + 18) % SHEET_PX;
        wrap(joint, y + 1, 2, 14, '#332113');
        wrap(joint - 5, y + 4, 2, 2, '#94a3b8');
        wrap(joint - 5, y + 10, 2, 2, '#94a3b8');
        wrap(joint + 4, y + 4, 2, 2, '#94a3b8');
        wrap(joint + 4, y + 10, 2, 2, '#94a3b8');
      }
    });

    // 5. Bifrost Cosmic Temple Stone (large staggered indigo-slate blocks)
    const bifrostStone = this.makeSheet((g, wrap) => {
      g.fillStyle = '#1b192b';
      g.fillRect(0, 0, SHEET_PX, SHEET_PX);
      const slabs = [
        [2, 2, 42, 28, '#2f2d47'], [46, 2, 40, 28, '#363352'], [88, 2, 38, 28, '#2c2a42'],
        [18, 32, 44, 30, '#34314f'], [64, 32, 40, 30, '#2d2b45'], [106, 32, 20, 30, '#363352'],
        [2, 64, 38, 30, '#363352'], [42, 64, 46, 30, '#2f2d47'], [90, 64, 36, 30, '#34314f'],
        [12, 96, 46, 30, '#2c2a42'], [60, 96, 40, 30, '#363352'], [102, 96, 24, 30, '#2f2d47'],
      ];
      for (const [x, y, w, h, col] of slabs) {
        wrap(x, y, w, h, col);
        wrap(x + 1, y + 1, w - 2, 2, 'rgba(165,180,252,0.08)');
      }
      wrap(44, 30, 8, 2, 'rgba(56,189,248,0.35)');
      wrap(88, 94, 10, 2, 'rgba(192,132,252,0.35)');
    });

    // 6. Valhalla Courtyard Stone (crisp Nordic slate pavers)
    const valhallaStone = this.makeSheet((g, wrap) => {
      g.fillStyle = '#1b202c';
      g.fillRect(0, 0, SHEET_PX, SHEET_PX);
      const slabs = [
        [2, 2, 40, 29, '#313747'], [44, 2, 42, 29, '#373e50'], [88, 2, 38, 29, '#2e3443'],
        [20, 33, 44, 29, '#363d4f'], [66, 33, 38, 29, '#303646'], [106, 33, 20, 29, '#373e50'],
        [2, 64, 42, 29, '#373e50'], [46, 64, 40, 29, '#2e3443'], [88, 64, 38, 29, '#343b4c'],
        [14, 95, 46, 31, '#313747'], [62, 95, 42, 31, '#373e50'], [106, 95, 20, 31, '#2e3443'],
      ];
      for (const [x, y, w, h, col] of slabs) {
        wrap(x, y, w, h, col);
        wrap(x + 1, y + 1, w - 2, 2, 'rgba(226,232,240,0.07)');
      }
      wrap(28, 12, 6, 4, '#434c61');
      wrap(94, 74, 5, 4, '#434c61');
    });

    // 7. Distinct Biome Boundary Tops (NEVER shapeless black voids!):
    // [0] Helheim snow-blanketed forest plateau, [1] Lake of Nine lush mossy highland,
    // [2] Bifrost astral monolith top, [3] Valhalla carved stone fortress rampart
    const cliffTop = [
      // Stage 1: Glacial Snow Plateau & Pine Forest Floor
      this.makeSheet((g, wrap) => {
        g.fillStyle = '#6e89a6';
        g.fillRect(0, 0, SHEET_PX, SHEET_PX);
        wrap(6, 8, 46, 26, '#87a3c0');
        wrap(62, 44, 52, 28, '#87a3c0');
        wrap(18, 82, 44, 24, '#9ab5d1');
        wrap(76, 94, 42, 22, '#58728f');
        wrap(14, 12, 24, 10, '#c7daec');
        wrap(72, 50, 26, 10, '#c7daec');
        for (let i = 0; i < 16; i++) {
          wrap((i * 31 + 9) % SHEET_PX, (i * 47 + 13) % SHEET_PX, 4, 3, i % 2 === 0 ? '#415870' : '#dceaf7');
        }
      }),
      // Stage 2: Lush Mossy Coastal Highland Turf
      this.makeSheet((g, wrap) => {
        g.fillStyle = '#2d4732';
        g.fillRect(0, 0, SHEET_PX, SHEET_PX);
        wrap(8, 10, 44, 26, '#3b5e41');
        wrap(64, 38, 48, 30, '#3b5e41');
        wrap(20, 78, 46, 28, '#48704e');
        wrap(80, 92, 38, 24, '#243a28');
        wrap(16, 16, 18, 8, '#5c8a5e');
        wrap(74, 48, 22, 9, '#5c8a5e');
        // Embedded coastal rocks
        wrap(52, 18, 10, 7, '#57655e');
        wrap(104, 72, 12, 8, '#57655e');
      }),
      // Stage 3: Carved Astral Monolith Top
      this.makeSheet((g, wrap) => {
        g.fillStyle = '#2a2547';
        g.fillRect(0, 0, SHEET_PX, SHEET_PX);
        wrap(4, 4, 56, 56, '#37315c');
        wrap(68, 4, 56, 56, '#322c54');
        wrap(4, 68, 56, 56, '#322c54');
        wrap(68, 68, 56, 56, '#37315c');
        wrap(24, 28, 16, 2, '#38bdf8');
        wrap(88, 92, 16, 2, '#c084fc');
      }),
      // Stage 4: Asgardian Carved Stone Fortress Rampart
      this.makeSheet((g, wrap) => {
        g.fillStyle = '#2b3244';
        g.fillRect(0, 0, SHEET_PX, SHEET_PX);
        for (let ry = 2; ry < SHEET_PX; ry += 32) {
          for (let rx = 2; rx < SHEET_PX; rx += 64) {
            const off = (ry / 32) % 2 === 0 ? 0 : 32;
            wrap(rx + off, ry, 60, 28, '#3d465e');
            wrap(rx + off + 2, ry + 2, 56, 3, '#515c7a');
          }
        }
        // Snow dust & golden Norse inlay on ramparts
        wrap(14, 10, 22, 8, '#cbd5e1');
        wrap(82, 74, 26, 8, '#cbd5e1');
        wrap(48, 46, 12, 3, '#d97706');
      }),
    ];

    // 8. Biome-Specific 2.5D Vertical Cliff / Wall Front Faces (128x32):
    // [0] Craggy Ice & Glacier Rock (NO bricks!), [1] Mossy Coastal Boulders,
    // [2] Astral Carved Monolith, [3] Valhalla Golden Fortress Masonry
    const makeFace = (fn) => {
      const c = document.createElement('canvas');
      c.width = SHEET_PX;
      c.height = HD_TILE;
      const g = c.getContext('2d');
      g.imageSmoothingEnabled = false;
      fn(g);
      return c;
    };
    const wallFace = [
      // Stage 1: Natural Craggy Glacial Cliff + Overhanging Snow Cornice & Icicles
      makeFace((g) => {
        g.fillStyle = '#27394d';
        g.fillRect(0, 0, SHEET_PX, HD_TILE);
        for (let x = 0; x < SHEET_PX; x += 16) {
          const w = 12 + (x % 5);
          g.fillStyle = (x / 16) % 2 === 0 ? '#3b536e' : '#31465e';
          g.fillRect(x + 1, 6, w, 23);
          g.fillStyle = '#537396';
          g.fillRect(x + 2, 7, 5, 16);
          g.fillStyle = '#1b2838';
          g.fillRect(x + w - 1, 8, 2, 22);
        }
        // Glacial ice veins
        g.fillStyle = '#7dd3fc';
        g.fillRect(22, 12, 3, 11);
        g.fillRect(86, 14, 3, 10);
        // Thick overhanging white snow cap + hanging icicles
        g.fillStyle = '#e6f0fa';
        g.fillRect(0, 0, SHEET_PX, 6);
        g.fillStyle = '#bfd4ea';
        g.fillRect(0, 5, SHEET_PX, 2);
        for (let ix = 5; ix < SHEET_PX; ix += 18) {
          g.fillStyle = '#e6f0fa';
          g.fillRect(ix, 6, 6, 3);
          g.fillStyle = '#bae6fd';
          g.fillRect(ix + 2, 9, 2, 4 + (ix % 3));
        }
      }),
      // Stage 2: Natural Rounded Coastal Boulders & Hanging Green Moss
      makeFace((g) => {
        g.fillStyle = '#222e28';
        g.fillRect(0, 0, SHEET_PX, HD_TILE);
        const rocks = [[1, 6, 28, 23], [31, 7, 34, 22], [67, 6, 26, 23], [95, 7, 31, 22]];
        for (const [rx, ry, rw, rh] of rocks) {
          g.fillStyle = '#414f48';
          g.fillRect(rx, ry, rw, rh);
          g.fillStyle = '#55665d';
          g.fillRect(rx + 2, ry + 2, rw - 8, 9);
          g.fillStyle = '#18211c';
          g.fillRect(rx, ry + rh - 2, rw, 3);
        }
        // Lush overhanging moss & vines
        g.fillStyle = '#4d7a4f';
        g.fillRect(0, 0, SHEET_PX, 6);
        g.fillStyle = '#659e67';
        for (let mx = 4; mx < SHEET_PX; mx += 16) {
          g.fillRect(mx, 2, 9, 5);
          g.fillRect(mx + 3, 7, 3, 5 + (mx % 4));
        }
      }),
      // Stage 3: Astral Ruin Monolith with Glowing Bifrost Runes
      makeFace((g) => {
        g.fillStyle = '#1b1730';
        g.fillRect(0, 0, SHEET_PX, HD_TILE);
        for (let bx = 0; bx < SHEET_PX; bx += 32) {
          g.fillStyle = '#393263';
          g.fillRect(bx + 2, 5, 28, 24);
          g.fillStyle = '#4c4382';
          g.fillRect(bx + 4, 7, 24, 6);
          g.fillStyle = '#38bdf8';
          g.fillRect(bx + 15, 11, 2, 12);
          g.fillRect(bx + 12, 15, 8, 2);
        }
        g.fillStyle = '#a78bfa';
        g.fillRect(0, 0, SHEET_PX, 4);
      }),
      // Stage 4: Grand Valhalla Carved Masonry & Golden Frieze
      makeFace((g) => {
        g.fillStyle = '#1b202e';
        g.fillRect(0, 0, SHEET_PX, HD_TILE);
        for (let bx = 0; bx < SHEET_PX; bx += 32) {
          g.fillStyle = '#3a435c';
          g.fillRect(bx + 1, 6, 30, 10);
          g.fillRect((bx + 16) % SHEET_PX + 1, 18, 30, 11);
          g.fillStyle = '#4f5b7a';
          g.fillRect(bx + 2, 7, 26, 3);
        }
        g.fillStyle = '#e2e8f0';
        g.fillRect(0, 0, SHEET_PX, 3);
        g.fillStyle = '#fbbf24';
        g.fillRect(0, 3, SHEET_PX, 3);
        g.fillStyle = '#b45309';
        g.fillRect(0, 16, SHEET_PX, 2);
      }),
    ];

    return { snow, ice, mossStone, pier, bifrostStone, valhallaStone, cliffTop, wallFace };
  }

  buildPropSprites() {
    const mk = (w, h, fn) => {
      const c = document.createElement('canvas');
      c.width = w; c.height = h;
      const g = c.getContext('2d');
      g.imageSmoothingEnabled = false;
      fn(g);
      return c;
    };
    const snowy_boulder = mk(24, 20, (g) => {
      g.fillStyle = '#1e293b'; g.fillRect(3, 6, 18, 12); g.fillRect(5, 4, 14, 14);
      g.fillStyle = '#475569'; g.fillRect(4, 7, 16, 10);
      g.fillStyle = '#64748b'; g.fillRect(5, 7, 12, 6);
      g.fillStyle = '#dce8f5'; g.fillRect(5, 4, 13, 5); g.fillRect(4, 6, 9, 4);
      g.fillStyle = '#f1f5f9'; g.fillRect(6, 4, 8, 2);
    });
    const barrel = mk(18, 22, (g) => {
      g.fillStyle = '#1c1917'; g.fillRect(3, 3, 12, 17); g.fillRect(2, 5, 14, 13);
      g.fillStyle = '#78350f'; g.fillRect(3, 5, 12, 13);
      g.fillStyle = '#92400e'; g.fillRect(5, 5, 8, 13);
      g.fillStyle = '#64748b'; g.fillRect(2, 7, 14, 2); g.fillRect(2, 14, 14, 2);
      g.fillStyle = '#451a03'; g.fillRect(4, 3, 10, 2);
    });
    const urn = mk(16, 20, (g) => {
      g.fillStyle = '#1c1917'; g.fillRect(4, 2, 8, 16); g.fillRect(2, 6, 12, 10);
      g.fillStyle = '#9a3412'; g.fillRect(3, 6, 10, 10);
      g.fillStyle = '#c2410c'; g.fillRect(5, 6, 5, 8);
      g.fillStyle = '#d97706'; g.fillRect(4, 2, 8, 3);
    });
    const rune_tablet = mk(18, 24, (g) => {
      g.fillStyle = '#0f172a'; g.fillRect(3, 2, 12, 20);
      g.fillStyle = '#475569'; g.fillRect(4, 3, 10, 18);
      g.fillStyle = '#64748b'; g.fillRect(5, 4, 8, 15);
      g.fillStyle = '#38bdf8'; g.fillRect(8, 6, 2, 10); g.fillRect(6, 9, 6, 2); g.fillRect(7, 13, 4, 2);
    });
    const broken_pillar = mk(22, 24, (g) => {
      g.fillStyle = '#0f172a'; g.fillRect(4, 10, 14, 12); g.fillRect(6, 6, 10, 6);
      g.fillStyle = '#475569'; g.fillRect(5, 11, 12, 10);
      g.fillStyle = '#64748b'; g.fillRect(6, 8, 9, 10);
      g.fillStyle = '#94a3b8'; g.fillRect(7, 7, 5, 3);
    });
    const shield_rack = mk(24, 22, (g) => {
      g.fillStyle = '#451a03'; g.fillRect(2, 5, 2, 15); g.fillRect(20, 5, 2, 15); g.fillRect(1, 8, 22, 2);
      g.fillStyle = '#991b1b'; g.fillRect(4, 6, 7, 7); g.fillStyle = '#1e3a8a'; g.fillRect(13, 6, 7, 7);
      g.fillStyle = '#fbbf24'; g.fillRect(7, 9, 2, 2); g.fillRect(16, 9, 2, 2);
    });
    const weapon_rack = mk(24, 22, (g) => {
      g.fillStyle = '#451a03'; g.fillRect(2, 4, 2, 16); g.fillRect(20, 4, 2, 16); g.fillRect(1, 8, 22, 2);
      g.fillStyle = '#cbd5e1'; g.fillRect(6, 2, 2, 13); g.fillRect(11, 3, 2, 12); g.fillRect(16, 2, 2, 13);
      g.fillStyle = '#d97706'; g.fillRect(5, 12, 4, 2); g.fillRect(15, 12, 4, 2);
    });
    const fire_crystal = mk(18, 22, (g) => {
      g.fillStyle = '#431407'; g.fillRect(7, 2, 4, 18); g.fillRect(4, 7, 10, 10);
      g.fillStyle = '#ea580c'; g.fillRect(5, 7, 8, 10); g.fillRect(7, 3, 4, 15);
      g.fillStyle = '#fdba74'; g.fillRect(7, 5, 3, 9);
      g.fillStyle = '#fef08a'; g.fillRect(8, 6, 1, 5);
    });
    return { snowy_boulder, barrel, urn, rune_tablet, broken_pillar, shield_rack, weapon_rack, fire_crystal };
  }

  setMap(cols, rows, tileBytes) {
    this.cols = cols;
    this.rows = rows;
    this.tiles = tileBytes;
    this.autoBoundaryLandmarks = [];
    if (!tileBytes) return;

    // Populate unclipped Y-sorted large biome landmarks across thick labyrinth wall interiors!
    let autoId = 9000;
    for (let r = 3; r < rows - 3; r += 4) {
      for (let c = 2; c < cols - 2; c += 5) {
        const jx = c + ((r * 3) % 2);
        const jy = r + ((c * 5) % 2) - 1;
        if (jx <= 1 || jx >= cols - 2 || jy <= 1 || jy >= rows - 3) continue;
        // Require solid wall core with wall below so landmark sits cleanly atop plateau/forest ridge
        if (!this.isWall(jx, jy) || !this.isWall(jx, jy + 1) || !this.isWall(jx, jy + 2)) continue;
        if (!this.isWall(jx - 1, jy) || !this.isWall(jx + 1, jy)) continue;
        const st = Math.floor(jx / STAGE_COLS);
        const h = this.hash2(jx, jy);
        let kind = null;
        if (st === 0) kind = h % 3 === 0 ? 'glacier_outcrop_large' : 'pine_cluster_large';
        else if (st === 1) kind = 'moss_cliff_large';
        else if (st === 2 && h < 60) kind = 'astral_monolith_large';
        else if (st === 3 && h < 48) kind = 'valhalla_pillar_large';
        if (kind) {
          this.autoBoundaryLandmarks.push({
            id: autoId++,
            kind,
            x: (jx + 0.5) * TILE,
            y: (jy + 0.8) * TILE,
            intact: true,
          });
        }
      }
    }
  }

  spriteReady(key) {
    const img = this.sprites[key];
    return Boolean(img && img.complete && img.naturalWidth > 0);
  }

  tileAt(c, r) {
    if (!this.tiles || c < 0 || r < 0 || c >= this.cols || r >= this.rows) return 3;
    return this.tiles[r * this.cols + c];
  }

  isWall(c, r) {
    return this.tileAt(c, r) === 3;
  }

  screenToWorld(clientX, clientY) {
    const target = this.canvas.hidden && this.canvas.parentElement ? this.canvas.parentElement : this.canvas;
    const rect = target.getBoundingClientRect();
    const sx = ((clientX - rect.left) / Math.max(1, rect.width)) * LOGICAL_W;
    const sy = ((clientY - rect.top) / Math.max(1, rect.height)) * LOGICAL_H;
    return { x: sx + this.cameraX, y: sy + this.cameraY };
  }

  spawnBurst(x, y, count, color, speedMin = 28, speedMax = 88, life = 0.38, size = 2.2) {
    for (let i = 0; i < count; i++) {
      const a = Math.random() * Math.PI * 2;
      const spd = speedMin + Math.random() * (speedMax - speedMin);
      this.particles.push({
        x, y,
        vx: Math.cos(a) * spd,
        vy: Math.sin(a) * spd - 12,
        life,
        maxLife: life,
        color,
        size: size + (Math.random() - 0.5) * 1.0,
        gravity: 95,
      });
    }
    if (this.particles.length > 220) {
      this.particles.splice(0, this.particles.length - 220);
    }
  }

  updateParticles(snapshot, timeMs) {
    const dt = 0.016;
    const p = snapshot.player;
    const speed = Math.hypot(p.vx, p.vy);

    // 1. Footstep snow/dust puffs
    if (speed > 45 && !p.dashing && timeMs - this.lastStepPuff > 130) {
      this.lastStepPuff = timeMs;
      const col = snapshot.stage_index === 0 ? '#e2eef8' : '#94a3b8';
      this.particles.push({
        x: p.x + (Math.random() - 0.5) * 6,
        y: p.y + 6,
        vx: -p.vx * 0.12 + (Math.random() - 0.5) * 10,
        vy: -10 - Math.random() * 10,
        life: 0.28,
        maxLife: 0.28,
        color: col,
        size: 2.2,
        gravity: 0,
      });
    }

    // 2. Flying Leviathan Axe frost/eitr trail
    if (snapshot.axe_projectile && !snapshot.axe_pinned && timeMs - this.lastAxeTrail > 22) {
      this.lastAxeTrail = timeMs;
      const a = snapshot.axe_projectile;
      this.particles.push({
        x: a.x + (Math.random() - 0.5) * 6,
        y: a.y + (Math.random() - 0.5) * 6,
        vx: (Math.random() - 0.5) * 18,
        vy: -10 - Math.random() * 12,
        life: 0.3,
        maxLife: 0.3,
        color: a.transformed ? '#e879f9' : (a.eitr_imbued ? '#34d399' : '#7dd3fc'),
        size: 2.5,
        gravity: 0,
      });
    }

    // 3. Slash arc sparks
    if (snapshot.slash_fx) {
      const sf = snapshot.slash_fx;
      const key = `${sf.origin_x.toFixed(1)},${sf.origin_y.toFixed(1)},${sf.combo_step}`;
      if (this.prevSlashId !== key) {
        this.prevSlashId = key;
        const ang = Math.atan2(sf.dir_y, sf.dir_x);
        const sx = sf.origin_x + Math.cos(ang) * sf.radius * 0.7;
        const sy = sf.origin_y + Math.sin(ang) * sf.radius * 0.7;
        this.spawnBurst(sx, sy, sf.combo_step === 3 ? 10 : 5, sf.combo_step === 3 ? '#7dd3fc' : '#f8fafc', 35, 95, 0.28, 2);
      }
    } else {
      this.prevSlashId = null;
    }

    // 4. Parry golden spark burst
    if (p.parrying && timeMs - this.lastParryBurst > 260) {
      this.lastParryBurst = timeMs;
      this.spawnBurst(p.x, p.y - 2, 8, '#fde047', 30, 80, 0.25, 2.2);
    }

    // 5. Enemy hit sparks & death dissolve animations
    const currentIds = new Set();
    for (const e of snapshot.enemies) {
      currentIds.add(e.id);
      this.prevEnemiesMap.set(e.id, { x: e.x, y: e.y, kind: e.kind, facing_x: e.facing_x });
      const prev = this.prevHpMap.get(e.id);
      if (prev !== undefined && e.hp < prev) {
        this.spawnBurst(e.x, e.y - 4, 7, '#fca5a5', 45, 115, 0.3, 2.2);
      }
      this.prevHpMap.set(e.id, e.hp);
    }
    for (const [id, info] of this.prevEnemiesMap.entries()) {
      if (!currentIds.has(id)) {
        this.prevEnemiesMap.delete(id);
        this.prevHpMap.delete(id);
        if (Math.hypot(info.x - snapshot.player.x, info.y - snapshot.player.y) < 360) {
          this.deathAnims.push({ ...info, life: 0.45, maxLife: 0.45 });
          this.spawnBurst(info.x, info.y - 4, 14, '#cbd5e1', 30, 95, 0.45, 2.5);
        }
      }
    }

    // 6. Crate / Urn / Barrel / Crystal shatter debris + persistent floor decals
    for (const pr of snapshot.props) {
      if (!pr.intact && !this.prevBrokenProps.has(pr.id)) {
        this.prevBrokenProps.add(pr.id);
        const col = pr.kind === 'ice_crystal' ? '#38bdf8'
          : (pr.kind === 'fire_crystal' ? '#fb923c' : '#b45309');
        this.spawnBurst(pr.x, pr.y - 4, 14, col, 45, 135, 0.45, 2.8);
        this.decals.push({ kind: pr.kind, x: pr.x, y: pr.y, life: 7.0, maxLife: 7.0 });
      }
    }

    // 7. Flame Cone W ember burst + scorch decal
    if (snapshot.cone_fx && !this.prevConeActive) {
      this.prevConeActive = true;
      const cf = snapshot.cone_fx;
      const ang = Math.atan2(cf.dir_y, cf.dir_x);
      this.decals.push({
        kind: 'scorch',
        x: cf.origin_x + Math.cos(ang) * 32,
        y: cf.origin_y + Math.sin(ang) * 32,
        life: 6.5,
        maxLife: 6.5,
      });
      for (let i = 0; i < 16; i++) {
        const a = ang + (Math.random() - 0.5) * 1.1;
        const spd = 65 + Math.random() * 95;
        this.particles.push({
          x: cf.origin_x + Math.cos(a) * 12,
          y: cf.origin_y + Math.sin(a) * 12,
          vx: Math.cos(a) * spd,
          vy: Math.sin(a) * spd - 15,
          life: 0.42,
          maxLife: 0.42,
          color: i % 2 === 0 ? '#fde047' : '#fb923c',
          size: 2.8,
          gravity: -25,
        });
      }
    } else if (!snapshot.cone_fx) {
      this.prevConeActive = false;
    }

    if (snapshot.axe_projectile && !snapshot.axe_pinned && timeMs - this.lastAxeDecal > 140) {
      this.lastAxeDecal = timeMs;
      this.decals.push({ kind: 'frost', x: snapshot.axe_projectile.x, y: snapshot.axe_projectile.y, life: 4.5, maxLife: 4.5 });
    }

    for (let i = this.decals.length - 1; i >= 0; i--) {
      this.decals[i].life -= dt;
      if (this.decals[i].life <= 0) this.decals.splice(i, 1);
    }
    if (this.decals.length > 60) this.decals.splice(0, this.decals.length - 60);

    for (let i = this.deathAnims.length - 1; i >= 0; i--) {
      this.deathAnims[i].life -= dt;
      if (this.deathAnims[i].life <= 0) this.deathAnims.splice(i, 1);
    }

    // Step particles
    for (let i = this.particles.length - 1; i >= 0; i--) {
      const pt = this.particles[i];
      pt.life -= dt;
      if (pt.life <= 0) {
        this.particles.splice(i, 1);
        continue;
      }
      pt.vy += pt.gravity * dt;
      pt.x += pt.vx * dt;
      pt.y += pt.vy * dt;
    }
  }

  render(snapshot, options = {}) {
    if (!snapshot) return;
    const timeMs = options.timeMs ?? performance.now();
    const t = timeMs / 1000;
    const vectorSight = Boolean(options.vectorSight);
    const ctx = this.ctx;
    ctx.imageSmoothingEnabled = false;

    if (snapshot.stage_transition !== null && snapshot.stage_transition !== undefined) {
      this.transitionBanner = { stage: snapshot.stage_transition, born: timeMs };
      this.spawnBurst(snapshot.player.x, snapshot.player.y, 18, '#7dd3fc', 35, 110, 0.55, 2.6);
    }
    if (snapshot.respawn_flash) {
      this.spawnBurst(snapshot.player.x, snapshot.player.y, 26, '#fde047', 40, 125, 0.65, 2.8);
      this.spawnBurst(snapshot.player.x, snapshot.player.y, 18, '#38bdf8', 25, 85, 0.55, 2.4);
    }

    this.updateParticles(snapshot, timeMs);

    const worldW = this.cols * TILE;
    const worldH = this.rows * TILE;
    const p = snapshot.player;
    const lookX = Math.max(-65, Math.min(65, (p.aim_x - p.x) * 0.12));
    const lookY = Math.max(-42, Math.min(42, (p.aim_y - p.y) * 0.12));
    const targetCamX = Math.max(0, Math.min(worldW - LOGICAL_W, p.x + lookX - LOGICAL_W * 0.5));
    const targetCamY = Math.max(0, Math.min(worldH - LOGICAL_H, p.y + lookY - LOGICAL_H * 0.5));
    this.cameraX += (targetCamX - this.cameraX) * 0.18;
    this.cameraY += (targetCamY - this.cameraY) * 0.18;

    const shake = snapshot.fx?.shake_intensity ?? 0;
    const shakeX = shake > 0.15 ? Math.sin(timeMs * 0.09) * shake : 0;
    const shakeY = shake > 0.15 ? Math.cos(timeMs * 0.11) * shake : 0;

    if (p.dashing && timeMs - this.lastDashSample > 24) {
      this.lastDashSample = timeMs;
      this.dashTrail.push({ x: p.x, y: p.y, vx: p.vx, born: timeMs });
      if (this.dashTrail.length > 6) this.dashTrail.shift();
    }
    this.dashTrail = this.dashTrail.filter((d) => timeMs - d.born < 220);

    const frozenSet = new Set((snapshot.frozen_tiles || []).map(([c, r]) => `${c},${r}`));

    ctx.save();
    this.drawBackdrop(ctx, snapshot.stage_index, t);

    ctx.scale(SCALE, SCALE);
    ctx.translate(-Math.round(this.cameraX - shakeX), -Math.round(this.cameraY - shakeY));

    // Layer 1: Seamless Biome Floor + 2.5D Cliffs + Shoreline Transitions + Deterministic Decals
    this.drawVisibleTiles(ctx, snapshot, frozenSet, t);
    this.drawStageLandmarksFloor(ctx, snapshot, t);
    this.drawDecals(ctx);

    // Layer 2A: Floor-Layer Combat Overlays (FOV Cones, Telegraphs under characters, Prism E, Flame W)
    this.drawGroundCombatEffects(ctx, snapshot, t, vectorSight);

    // Layer 2B: Y-Sorted World Entities + Enemy Death Dissolve Animations
    this.drawSortedEntities(ctx, snapshot, t);
    this.drawDeathAnims(ctx);

    // Layer 2C: Crescent Slash, Weapon Swing, Projectiles, Burst Particles, Shockwave, Floating Text, Aim Crosshair
    this.drawProjectilesAndParticles(ctx, snapshot, t);
    this.drawDiegeticInteractPrompt(ctx, snapshot, t);

    // Layer 2D: [TAB] Mimir's Vector Sight
    if (vectorSight) {
      this.drawVectorSightHologram(ctx, snapshot);
    }

    ctx.restore();

    // Layer 3: Ambient Darkness + Lightmap Pass, Foreground Atmosphere, Vignette, Mini-Map, & Boss Banner
    this.drawLightmapPass(ctx, snapshot, Math.round(this.cameraX - shakeX), Math.round(this.cameraY - shakeY));
    this.drawForegroundAtmosphere(ctx, snapshot, t);
    this.drawMiniMap(ctx, snapshot);
    this.drawTopBossBanner(ctx, snapshot);
  }

  drawBackdrop(ctx, stageIndex, t) {
    const palettes = [
      ['#1a2d42', '#223a54', '#162738'], // Stage 1: Helheim sub-arctic glacial mist
      ['#09242e', '#0e3642', '#09222b'], // Stage 2: Lake of Nine deep Nordic fjord
      ['#070716', '#161138', '#29154f'], // Stage 3: Bifrost cosmic nebula
      ['#181524', '#261e30', '#1a1522'], // Stage 4: Valhalla golden twilight
    ];
    const [c0, c1, c2] = palettes[stageIndex] || palettes[0];
    const g = ctx.createLinearGradient(0, 0, 0, VIEW_H);
    g.addColorStop(0, c0);
    g.addColorStop(0.55, c1);
    g.addColorStop(1, c2);
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, VIEW_W, VIEW_H);

    if (stageIndex === 2) {
      // Soft glowing Bifrost cosmic nebula clouds in Stage 3 void
      const neb = ctx.createRadialGradient(VIEW_W * 0.65, VIEW_H * 0.4, 20, VIEW_W * 0.65, VIEW_H * 0.4, 320);
      neb.addColorStop(0, 'rgba(168, 85, 247, 0.22)');
      neb.addColorStop(0.5, 'rgba(56, 189, 248, 0.12)');
      neb.addColorStop(1, 'rgba(0, 0, 0, 0)');
      ctx.fillStyle = neb;
      ctx.fillRect(0, 0, VIEW_W, VIEW_H);
    }

    if (stageIndex >= 2) {
      for (const s of this.stars) {
        const sx = ((s.x - this.cameraX * 0.4) % VIEW_W + VIEW_W) % VIEW_W;
        const sy = ((s.y - this.cameraY * 0.4) % VIEW_H + VIEW_H) % VIEW_H;
        const alpha = 0.35 + 0.45 * Math.sin(t * 2.2 + s.twinkle);
        ctx.fillStyle = `rgba(216, 236, 255, ${alpha.toFixed(2)})`;
        ctx.fillRect(sx, sy, s.r, s.r);
      }
    }
  }

  drawSheetTile(ctx, fallbackSheet, c, r, x, y, pngKey = null) {
    const src = (pngKey && this.spriteReady(pngKey)) ? this.sprites[pngKey] : fallbackSheet;
    const sx = (c & 3) * HD_TILE;
    const sy = (r & 3) * HD_TILE;
    ctx.drawImage(src, sx, sy, HD_TILE, HD_TILE, x, y, TILE, TILE);
  }

  drawCliffFaceTile(ctx, stage, c, syHalf, shPx, x, y) {
    const keys = ['cliff_helheim', 'cliff_lake', 'cliff_bifrost', 'cliff_valhalla'];
    const key = keys[stage] || keys[0];
    if (this.spriteReady(key)) {
      ctx.drawImage(this.sprites[key], (c & 3) * HD_TILE, syHalf, HD_TILE, shPx, x, y, TILE, TILE);
    } else {
      const face = this.sheets.wallFace[stage] || this.sheets.wallFace[0];
      ctx.drawImage(face, (c & 3) * HD_TILE, 0, HD_TILE, HD_TILE, x, y, TILE, TILE);
    }
  }

  drawVisibleTiles(ctx, snapshot, frozenSet, t) {
    if (!this.tiles) return;
    const c0 = Math.max(0, Math.floor(this.cameraX / TILE) - 1);
    const c1 = Math.min(this.cols - 1, Math.ceil((this.cameraX + LOGICAL_W) / TILE) + 1);
    const r0 = Math.max(0, Math.floor(this.cameraY / TILE) - 1);
    const r1 = Math.min(this.rows - 1, Math.ceil((this.cameraY + LOGICAL_H) / TILE) + 1);

    if (!snapshot.serpent_summoned && c1 >= 76 && c0 <= 105) {
      this.drawSubmergedSerpentShadow(ctx, t);
    }

    for (let r = r0; r <= r1; r++) {
      for (let c = c0; c <= c1; c++) {
        const code = this.tiles[r * this.cols + c];
        const x = c * TILE;
        const y = r * TILE;
        const h = this.hash2(c, r);
        const stage = Math.floor(c / STAGE_COLS);

        switch (code) {
          case 0: // Snow (rich painted pixel-art sheet)
            this.drawSheetTile(ctx, this.sheets.snow, c, r, x, y, 'tile_snow');
            break;
          case 1: // Ice
            this.drawSheetTile(ctx, this.sheets.ice, c, r, x, y);
            break;
          case 2: { // Wind Corridor
            this.drawSheetTile(ctx, this.sheets.snow, c, r, x, y, 'tile_snow');
            ctx.fillStyle = 'rgba(125, 211, 252, 0.20)';
            ctx.fillRect(x, y, TILE, TILE);
            const wy = ((y + Math.floor(-t * 54)) % TILE + TILE) % TILE;
            ctx.fillStyle = 'rgba(240, 249, 255, 0.55)';
            ctx.fillRect(x + 3 + (h % 9), y + wy, 1.5, 5);
            break;
          }
          case 3: { // True 2-Tile-Tall 2.5D Cliff & Fortress Wall Architecture!
            const wallN = this.isWall(c, r - 1);
            const wallS = this.isWall(c, r + 1);
            const wallS2 = this.isWall(c, r + 2);
            const wallW = this.isWall(c - 1, r);
            const wallE = this.isWall(c + 1, r);

            if (!wallS) {
              // Bottom half of 2-tile vertical cliff facade (or full facade if single-tile pillar)
              if (wallN) {
                this.drawCliffFaceTile(ctx, stage, c, 32, 32, x, y);
              } else {
                this.drawCliffFaceTile(ctx, stage, c, 0, 64, x, y);
              }
              if (!wallW) { ctx.fillStyle = 'rgba(2, 6, 23, 0.36)'; ctx.fillRect(x, y, 2, TILE); }
              if (!wallE) { ctx.fillStyle = 'rgba(2, 6, 23, 0.36)'; ctx.fillRect(x + TILE - 2, y, 2, TILE); }
              // Grounded dark rock/mortar base line
              ctx.fillStyle = 'rgba(2, 6, 23, 0.45)';
              ctx.fillRect(x, y + TILE - 2, TILE, 2);
            } else if (!wallS2) {
              // Upper half of 2-tile vertical cliff facade (overhanging snow/moss/frieze crown!)
              this.drawCliffFaceTile(ctx, stage, c, 0, 32, x, y);
              if (!wallW) { ctx.fillStyle = 'rgba(2, 6, 23, 0.28)'; ctx.fillRect(x, y, 2, TILE); }
              if (!wallE) { ctx.fillStyle = 'rgba(2, 6, 23, 0.28)'; ctx.fillRect(x + TILE - 2, y, 2, TILE); }
              if (stage === 3 && h < 20 && wallW && wallE) {
                ctx.fillStyle = '#991b1b';
                ctx.fillRect(x + 5, y + 6, 6, 10);
                ctx.fillStyle = '#fbbf24';
                ctx.fillRect(x + 5, y + 6, 6, 1.5);
              }
            } else {
              // High plateau / cliff roof interior
              const topKeys = ['tile_snow', null, 'tile_bifrost_stone', 'tile_valhalla_stone'];
              const topSheet = this.sheets.cliffTop[stage] || this.sheets.cliffTop[0];
              this.drawSheetTile(ctx, topSheet, c, r, x, y, topKeys[stage]);
              if (stage === 0) {
                ctx.fillStyle = 'rgba(15, 32, 52, 0.24)';
                ctx.fillRect(x, y, TILE, TILE);
              } else if (stage === 3) {
                ctx.fillStyle = 'rgba(10, 14, 26, 0.28)';
                ctx.fillRect(x, y, TILE, TILE);
              }
              const rimCols = ['#eef6ff', '#7cb377', '#7dd3fc', '#fbbf24'];
              ctx.fillStyle = rimCols[stage] || '#eef6ff';
              if (!wallN) ctx.fillRect(x, y, TILE, 2.5);
              if (!wallW) ctx.fillRect(x, y, 2.5, TILE);
              if (!wallE) ctx.fillRect(x + TILE - 2.5, y, 2.5, TILE);
              if (stage === 3 && (!wallW || !wallE || !wallN) && ((c + r) % 2 === 0)) {
                ctx.fillStyle = '#556280';
                ctx.fillRect(x + 3, y + 3, 10, 6);
                ctx.fillStyle = '#e2e8f0';
                ctx.fillRect(x + 3, y + 3, 10, 2);
              }
            }
            break;
          }
          case 4: { // Pond / Helheim River (freezable by Q!)
            if (frozenSet.has(`${c},${r}`)) {
              this.drawSheetTile(ctx, this.sheets.ice, c, r, x, y);
              ctx.strokeStyle = 'rgba(224, 242, 254, 0.7)';
              ctx.lineWidth = 1;
              ctx.strokeRect(x + 0.5, y + 0.5, TILE - 1, TILE - 1);
            } else {
              ctx.fillStyle = '#0c3b5e';
              ctx.fillRect(x, y, TILE, TILE);
              if (this.tileAt(c - 1, r) !== 4) {
                ctx.fillStyle = '#bae6fd';
                ctx.fillRect(x, y, 2, TILE);
              }
              if (this.tileAt(c + 1, r) !== 4) {
                ctx.fillStyle = '#bae6fd';
                ctx.fillRect(x + TILE - 2, y, 2, TILE);
              }
              const rip = Math.sin(t * 3.2 + c + r) * 2;
              ctx.fillStyle = 'rgba(125, 211, 252, 0.42)';
              ctx.fillRect(x + 3 + rip, y + 6, 8, 1.5);
            }
            break;
          }
          case 5: { // Lake of Nine Water with crisp sandy-pebble bank & animated surf foam
            ctx.fillStyle = '#0d4352';
            ctx.fillRect(x, y, TILE, TILE);
            const isLand = (tc, tr) => {
              const td = this.tileAt(tc, tr);
              return td === 10 || td === 7 || td === 3 || (td === 6 && snapshot.serpent_summoned);
            };
            const foam = 0.45 + 0.2 * Math.sin(t * 3.5 + c * 0.8 + r * 0.6);
            ctx.fillStyle = `rgba(167, 243, 208, ${foam.toFixed(2)})`;
            if (isLand(c, r - 1)) ctx.fillRect(x, y, TILE, 2.5);
            if (isLand(c, r + 1)) ctx.fillRect(x, y + TILE - 2, TILE, 2);
            if (isLand(c - 1, r)) ctx.fillRect(x, y, 2, TILE);
            if (isLand(c + 1, r)) ctx.fillRect(x + TILE - 2, y, 2, TILE);
            if ((c + r + Math.floor(t * 2)) % 5 === 0) {
              ctx.fillStyle = 'rgba(110, 231, 183, 0.25)';
              ctx.fillRect(x + 3, y + 8, 9, 1);
            }
            break;
          }
          case 6: { // Sunken Causeway
            if (snapshot.serpent_summoned) {
              this.drawSheetTile(ctx, this.sheets.mossStone, c, r, x, y, 'tile_moss_stone');
            } else {
              ctx.fillStyle = 'rgba(16, 62, 74, 0.88)';
              ctx.fillRect(x, y, TILE, TILE);
              ctx.fillStyle = 'rgba(148, 163, 184, 0.14)';
              ctx.fillRect(x + 2, y + 2, TILE - 4, TILE - 4);
            }
            break;
          }
          case 7: { // Pier + wooden pilings extending into water below!
            this.drawSheetTile(ctx, this.sheets.pier, c, r, x, y);
            if (this.tileAt(c, r + 1) === 5 && (c & 1) === 0) {
              ctx.fillStyle = '#3d2716';
              ctx.fillRect(x + 5, y + TILE - 2, 5, 6);
              ctx.fillStyle = 'rgba(167, 243, 208, 0.35)';
              ctx.fillRect(x + 3, y + TILE + 3, 9, 1.5);
            }
            break;
          }
          case 8: { // Cosmic Chasm + 2.5D Hanging Floating-Island Under-Cliff!
            const up = this.tileAt(c, r - 1);
            const up2 = this.tileAt(c, r - 2);
            if (up === 10 || (up === 9 && snapshot.bridge_open)) {
              // Upper tier of hanging rocky island skirt directly beneath floating island edge
              ctx.fillStyle = '#262142';
              ctx.fillRect(x, y, TILE, TILE);
              ctx.fillStyle = '#38315e';
              ctx.fillRect(x + 2, y, TILE - 4, TILE - 3);
              ctx.fillStyle = '#7dd3fc';
              ctx.fillRect(x, y, TILE, 1.5);
              if ((c & 1) === 0) {
                ctx.fillStyle = 'rgba(56, 189, 248, 0.45)';
                ctx.fillRect(x + 7, y + 5, 2, 7);
              }
            } else if (up2 === 10 && up === 8) {
              // Lower tapered root of floating island skirt
              ctx.fillStyle = '#19152e';
              ctx.fillRect(x + 3, y, TILE - 6, 10);
              ctx.fillStyle = '#2a244a';
              ctx.fillRect(x + 5, y, TILE - 10, 6);
            } else if (h < 7) {
              const bob = Math.sin(t * 1.6 + c) * 2.5;
              ctx.fillStyle = '#2e294e';
              ctx.fillRect(x + 3, y + 4 + bob, 9, 8);
              ctx.fillStyle = '#4c4375';
              ctx.fillRect(x + 3, y + 4 + bob, 9, 2.5);
            }
            break;
          }
          case 9: { // Bifrost Bridge with glowing diamond rune pattern
            if (snapshot.bridge_open) {
              const pulse = 0.68 + 0.25 * Math.sin(t * 5 + c * 0.5);
              ctx.fillStyle = `rgba(56, 189, 248, ${pulse.toFixed(2)})`;
              ctx.fillRect(x, y, TILE, TILE);
              ctx.fillStyle = 'rgba(253, 224, 71, 0.78)';
              ctx.fillRect(x, y + 1, TILE, 1.5);
              ctx.fillRect(x, y + TILE - 2.5, TILE, 1.5);
              ctx.fillStyle = 'rgba(224, 242, 254, 0.55)';
              ctx.fillRect(x + 6, y + 6, 4, 4);
            } else {
              ctx.fillStyle = 'rgba(56, 189, 248, 0.08)';
              ctx.fillRect(x + 5, y + 6, 6, 4);
            }
            break;
          }
          case 10: { // Rich Painted Stone Pavers + Organic Corner/Rim Transitions!
            const pngKey = stage === 2 ? 'tile_bifrost_stone' : (stage === 1 ? 'tile_moss_stone' : 'tile_valhalla_stone');
            const fbSheet = stage === 2 ? this.sheets.bifrostStone : (stage === 1 ? this.sheets.mossStone : this.sheets.valhallaStone);
            this.drawSheetTile(ctx, fbSheet, c, r, x, y, pngKey);
            if (stage === 2) {
              ctx.fillStyle = '#7dd3fc';
              if (this.tileAt(c, r - 1) === 8) ctx.fillRect(x, y, TILE, 2);
              if (this.tileAt(c - 1, r) === 8) ctx.fillRect(x, y, 2, TILE);
              if (this.tileAt(c + 1, r) === 8) ctx.fillRect(x + TILE - 2, y, 2, TILE);
              ctx.fillStyle = '#c084fc';
              if (this.tileAt(c, r + 1) === 8) ctx.fillRect(x, y + TILE - 2, TILE, 2);
            } else if (stage === 1) {
              ctx.fillStyle = '#8aa387';
              if (this.tileAt(c, r - 1) === 5) ctx.fillRect(x, y, TILE, 1.5);
              if (this.tileAt(c - 1, r) === 5) ctx.fillRect(x, y, 1.5, TILE);
              if (this.tileAt(c + 1, r) === 5) ctx.fillRect(x + TILE - 1.5, y, 1.5, TILE);
            }
            break;
          }
          case 11: { // Boss Gate -> Glowing Bifrost Portal & Stone Steps when unlocked!
            const gateStage = Math.max(0, Math.floor(c / STAGE_COLS) - 1);
            const open = (snapshot.boss_cleared_mask & (1 << gateStage)) !== 0;
            this.drawSheetTile(ctx, this.sheets.valhallaStone, c, r, x, y);
            if (!open) {
              ctx.fillStyle = 'rgba(124, 45, 18, 0.88)';
              ctx.fillRect(x + 2, y, TILE - 4, TILE);
              ctx.fillStyle = '#fbbf24';
              ctx.fillRect(x + 6.5, y, 3, TILE);
            } else {
              // Carved steps + shimmering Bifrost Realm Portal
              ctx.fillStyle = '#475569';
              ctx.fillRect(x, y + 1, TILE, 3);
              ctx.fillRect(x, y + 6, TILE, 3);
              ctx.fillRect(x, y + 11, TILE, 3);
              const pulse = 0.55 + 0.35 * Math.sin(t * 6 + r);
              ctx.fillStyle = `rgba(56, 189, 248, ${pulse.toFixed(2)})`;
              ctx.fillRect(x + 3, y, TILE - 6, TILE);
              ctx.fillStyle = 'rgba(253, 224, 71, 0.75)';
              ctx.fillRect(x + 6, y + 2, 4, TILE - 4);
            }
            break;
          }
          case 12: { // Gear Gate
            this.drawSheetTile(ctx, this.sheets.mossStone, c, r, x, y);
            if (!snapshot.axe_pinned) {
              ctx.fillStyle = '#1e293b';
              ctx.fillRect(x + 2, y, TILE - 4, TILE);
              ctx.fillStyle = '#94a3b8';
              ctx.fillRect(x + 3.5, y, 2, TILE);
              ctx.fillRect(x + 10.5, y, 2, TILE);
            }
            break;
          }
        }

        // Organic scalloped edge blending & corner rounding (erases 90-degree blocky tile seams!)
        if ((code === 1 || code === 4) && stage === 0) {
          const nSnow = this.tileAt(c, r - 1) === 0;
          const sSnow = this.tileAt(c, r + 1) === 0;
          const wSnow = this.tileAt(c - 1, r) === 0;
          const eSnow = this.tileAt(c + 1, r) === 0;
          ctx.fillStyle = '#d9e8f6';
          if (nSnow) {
            ctx.beginPath();
            ctx.arc(x + 4, y + 1, 3.5, 0, Math.PI);
            ctx.arc(x + 12, y + 1, 3.2, 0, Math.PI);
            ctx.fill();
          }
          if (sSnow) {
            ctx.beginPath();
            ctx.arc(x + 5, y + TILE - 1, 3.2, Math.PI, Math.PI * 2);
            ctx.arc(x + 12, y + TILE - 1, 3.0, Math.PI, Math.PI * 2);
            ctx.fill();
          }
          if (wSnow) ctx.fillRect(x, y + 3, 2.5, 10);
          if (eSnow) ctx.fillRect(x + TILE - 2.5, y + 3, 2.5, 10);
          // Round 90-degree inner corners with natural snowbanks!
          if (nSnow && wSnow) { ctx.beginPath(); ctx.arc(x, y, 6.5, 0, Math.PI * 0.5); ctx.lineTo(x, y); ctx.fill(); }
          if (nSnow && eSnow) { ctx.beginPath(); ctx.arc(x + TILE, y, 6.5, Math.PI * 0.5, Math.PI); ctx.lineTo(x + TILE, y); ctx.fill(); }
          if (sSnow && wSnow) { ctx.beginPath(); ctx.arc(x, y + TILE, 6.5, Math.PI * 1.5, Math.PI * 2); ctx.lineTo(x, y + TILE); ctx.fill(); }
          if (sSnow && eSnow) { ctx.beginPath(); ctx.arc(x + TILE, y + TILE, 6.5, Math.PI, Math.PI * 1.5); ctx.lineTo(x + TILE, y + TILE); ctx.fill(); }
        } else if (code === 5) {
          const land = (tc, tr) => {
            const t2 = this.tileAt(tc, tr);
            return t2 === 10 || t2 === 3 || (t2 === 6 && snapshot.serpent_summoned);
          };
          const nL = land(c, r - 1), sL = land(c, r + 1), wL = land(c - 1, r), eL = land(c + 1, r);
          ctx.fillStyle = '#475950';
          if (nL && wL) { ctx.beginPath(); ctx.arc(x, y, 6, 0, Math.PI * 0.5); ctx.lineTo(x, y); ctx.fill(); }
          if (nL && eL) { ctx.beginPath(); ctx.arc(x + TILE, y, 6, Math.PI * 0.5, Math.PI); ctx.lineTo(x + TILE, y); ctx.fill(); }
          if (sL && wL) { ctx.beginPath(); ctx.arc(x, y + TILE, 6, Math.PI * 1.5, Math.PI * 2); ctx.lineTo(x, y + TILE); ctx.fill(); }
          if (sL && eL) { ctx.beginPath(); ctx.arc(x + TILE, y + TILE, 6, Math.PI, Math.PI * 1.5); ctx.lineTo(x + TILE, y + TILE); ctx.fill(); }
        } else if (code === 8) {
          const stn = (tc, tr) => this.tileAt(tc, tr) === 10;
          const nS = stn(c, r - 1), sS = stn(c, r + 1), wS = stn(c - 1, r), eS = stn(c + 1, r);
          ctx.fillStyle = '#363259';
          if (nS && wS) { ctx.beginPath(); ctx.arc(x, y, 5.5, 0, Math.PI * 0.5); ctx.lineTo(x, y); ctx.fill(); }
          if (nS && eS) { ctx.beginPath(); ctx.arc(x + TILE, y, 5.5, Math.PI * 0.5, Math.PI); ctx.lineTo(x + TILE, y); ctx.fill(); }
          if (sS && wS) { ctx.beginPath(); ctx.arc(x, y + TILE, 5.5, Math.PI * 1.5, Math.PI * 2); ctx.lineTo(x, y + TILE); ctx.fill(); }
          if (sS && eS) { ctx.beginPath(); ctx.arc(x + TILE, y + TILE, 5.5, Math.PI, Math.PI * 1.5); ctx.lineTo(x + TILE, y + TILE); ctx.fill(); }
        }

        // Deep 2.5D Ambient Occlusion drop shadow below 2-tile cliffs!
        if (code !== 3 && code !== 5 && code !== 8) {
          if (r > 0 && this.isWall(c, r - 1)) {
            const ao = ctx.createLinearGradient(0, y, 0, y + 9);
            ao.addColorStop(0, 'rgba(2, 6, 23, 0.52)');
            ao.addColorStop(1, 'rgba(2, 6, 23, 0)');
            ctx.fillStyle = ao;
            ctx.fillRect(x, y, TILE, 9);
          } else if (h < 8 && code !== 7 && code !== 9) {
            // Subtle non-colliding grass tufts / carved floor runes / frost pebbles
            if (stage === 0) {
              ctx.fillStyle = '#8fa6bf';
              ctx.fillRect(x + 5, y + 9, 2, 1.5);
              ctx.fillRect(x + 8, y + 11, 1.5, 1.5);
            } else if (stage === 1) {
              ctx.fillStyle = '#6a9668';
              ctx.fillRect(x + 4, y + 8, 2, 3);
              ctx.fillRect(x + 7, y + 9, 2, 2);
            } else {
              ctx.fillStyle = stage === 2 ? 'rgba(125,211,252,0.3)' : 'rgba(251,191,36,0.24)';
              ctx.fillRect(x + 6, y + 6, 4, 1);
              ctx.fillRect(x + 7, y + 5, 1, 4);
            }
          }
        }
      }
    }
  }

  drawSubmergedSerpentShadow(ctx, t) {
    ctx.save();
    ctx.strokeStyle = 'rgba(6, 22, 30, 0.78)';
    ctx.lineWidth = 34;
    ctx.lineCap = 'round';
    ctx.beginPath();
    for (let i = 0; i <= 20; i++) {
      const wx = (79 + i * 1.2) * TILE;
      const wy = (15 + Math.sin(t * 0.9 + i * 0.45) * 6.5) * TILE;
      if (i === 0) ctx.moveTo(wx, wy);
      else ctx.lineTo(wx, wy);
    }
    ctx.stroke();
    ctx.restore();
  }

  drawStageLandmarksFloor(ctx, snapshot, t) {
    // Stage 1: Subtle frost rune ring at spawn clearing
    ctx.save();
    ctx.strokeStyle = 'rgba(125, 211, 252, 0.16)';
    ctx.lineWidth = 1.5;
    ctx.beginPath(); ctx.arc(4 * TILE, 22 * TILE, 26, 0, Math.PI * 2); ctx.stroke();

    // Arrival Stone Staircases at Stage 2, 3, 4 entrances (c=61..62, 121..122, 181..182)
    for (const sc of [61, 121, 181]) {
      const sx = sc * TILE, sy = 19 * TILE;
      ctx.fillStyle = 'rgba(15, 23, 42, 0.35)';
      ctx.fillRect(sx, sy, TILE * 2, TILE * 6);
      for (let step = 0; step < 4; step++) {
        ctx.fillStyle = step % 2 === 0 ? '#475569' : '#334155';
        ctx.fillRect(sx + step * 7, sy + 2, 6, TILE * 6 - 4);
      }
      ctx.strokeStyle = 'rgba(56, 189, 248, 0.4)';
      ctx.lineWidth = 1;
      ctx.strokeRect(sx, sy, TILE * 2, TILE * 6);
    }

    // Stage 1: Winding snowy stepping-stone trail guiding exploration through forest -> ice lake -> river
    ctx.fillStyle = 'rgba(148, 163, 184, 0.35)';
    for (const [tc, tr] of [[6,22],[9,20],[10,16],[10,11],[14,9],[18,9],[22,28],[22,32],[32,32],[37,32],[41,14],[47,18]]) {
      ctx.fillRect(tc * TILE + 3, tr * TILE + 5, 10, 6);
    }

    // Stage 3: Golden inlaid Rune Circle under Bifrost Altar (c=144.5, r=21.5) & Astral conduit lines
    const altarProp = snapshot.props?.find((p) => p.kind === 'bifrost_altar');
    const ax = altarProp ? altarProp.x : 144.5 * TILE;
    const ay = altarProp ? altarProp.y : 21.5 * TILE;
    ctx.strokeStyle = 'rgba(251, 191, 36, 0.58)';
    ctx.lineWidth = 1.5;
    ctx.beginPath(); ctx.arc(ax, ay, 30, 0, Math.PI * 2); ctx.stroke();
    ctx.beginPath(); ctx.arc(ax, ay, 20, 0, Math.PI * 2); ctx.stroke();

    // Stage 4: Royal Crimson & Gold Runners down Twin Einherjar Wings + Grand Carved Yggdrasil Relief
    for (const wy of [11.5 * TILE, 30.5 * TILE]) {
      ctx.fillStyle = 'rgba(153, 27, 27, 0.55)';
      ctx.fillRect(186 * TILE, wy, 13 * TILE, 16);
      ctx.fillStyle = 'rgba(251, 191, 36, 0.55)';
      ctx.fillRect(186 * TILE, wy, 13 * TILE, 1.5);
      ctx.fillRect(186 * TILE, wy + 14.5, 13 * TILE, 1.5);
    }

    const vx = 219 * TILE, vy = 22 * TILE;
    const eigenGlow = snapshot.boss?.eigen_shield_active
      ? `rgba(250, 204, 21, ${(0.52 + 0.16 * Math.sin(t * 4)).toFixed(2)})`
      : 'rgba(251, 191, 36, 0.28)';
    ctx.strokeStyle = eigenGlow;
    ctx.lineWidth = 2;
    ctx.beginPath(); ctx.arc(vx, vy, 78, 0, Math.PI * 2); ctx.stroke();
    ctx.beginPath(); ctx.arc(vx, vy, 60, 0, Math.PI * 2); ctx.stroke();
    // Stylized Yggdrasil Tree-of-Life branches & roots carved into center medallion
    for (let i = 0; i < 8; i++) {
      const a = (i * Math.PI) / 4;
      ctx.beginPath();
      ctx.moveTo(vx + Math.cos(a) * 14, vy + Math.sin(a) * 14);
      ctx.quadraticCurveTo(
        vx + Math.cos(a + 0.28) * 38,
        vy + Math.sin(a + 0.28) * 38,
        vx + Math.cos(a) * 58,
        vy + Math.sin(a) * 58
      );
      ctx.stroke();
    }
    ctx.restore();
  }

  drawGroundCombatEffects(ctx, snapshot, t, vectorSight) {
    // 0. Colored Ground Bounce-Light Pools around Braziers, Blue Torches, Crystals, Altar, & Jormungandr!
    ctx.save();
    ctx.globalCompositeOperation = 'lighter';
    for (const pr of snapshot.props) {
      if (!pr.intact) continue;
      if (pr.x < this.cameraX - 80 || pr.x > this.cameraX + LOGICAL_W + 80) continue;
      let col = null, rad = 42;
      if (pr.kind === 'brazier') {
        col = snapshot.boss?.eigen_shield_active ? 'rgba(56, 189, 248, 0.18)' : 'rgba(251, 146, 60, 0.20)';
        rad = 54 + Math.sin(t * 7 + pr.id) * 4;
      } else if (pr.kind === 'blue_torch' || pr.kind === 'ice_crystal') {
        col = 'rgba(56, 189, 248, 0.16)';
        rad = 44;
      } else if (pr.kind === 'fire_crystal') {
        col = 'rgba(249, 115, 22, 0.18)';
        rad = 44;
      } else if (pr.kind === 'bifrost_altar' || pr.kind === 'crystal_receptor') {
        col = 'rgba(192, 132, 252, 0.22)';
        rad = 58;
      } else if (pr.kind === 'jormungandr_head' && snapshot.serpent_summoned) {
        col = 'rgba(52, 211, 153, 0.18)';
        rad = 68;
      }
      if (col) {
        const g = ctx.createRadialGradient(pr.x, pr.y + 2, 2, pr.x, pr.y + 2, rad);
        g.addColorStop(0, col);
        g.addColorStop(1, 'rgba(0, 0, 0, 0)');
        ctx.fillStyle = g;
        ctx.beginPath(); ctx.ellipse(pr.x, pr.y + 3, rad, rad * 0.62, 0, 0, Math.PI * 2); ctx.fill();
      }
    }
    ctx.restore();

    // 0B. Subtle Rune Objective Wayfinder Chevron around Kratos's feet!
    this.drawObjectiveWayfinder(ctx, snapshot, t);

    for (const e of snapshot.enemies) {
      if (e.kind === 'wisp') continue;
      const ang = Math.atan2(e.facing_y, e.facing_x);
      const half = (e.fov_deg * 0.5 * Math.PI) / 180;
      ctx.fillStyle = e.alerted
        ? 'rgba(239, 68, 68, 0.14)'
        : (vectorSight ? 'rgba(250, 204, 21, 0.24)' : 'rgba(250, 204, 21, 0.08)');
      ctx.beginPath();
      ctx.moveTo(e.x, e.y);
      ctx.arc(e.x, e.y, e.fov_range, ang - half, ang + half);
      ctx.closePath();
      ctx.fill();
    }

    for (const e of snapshot.enemies) {
      if (!e.telegraph_target) continue;
      const [tx, ty] = e.telegraph_target;
      const prog = Math.max(0.05, Math.min(1, e.telegraph_progress || 0));
      if (e.kind === 'wisp') {
        ctx.save();
        ctx.strokeStyle = `rgba(251, 113, 133, ${(0.35 + prog * 0.55).toFixed(2)})`;
        ctx.lineWidth = 1.2 + prog * 1.2;
        ctx.setLineDash([4, 3]);
        ctx.beginPath(); ctx.moveTo(e.x, e.y); ctx.lineTo(tx, ty); ctx.stroke();
        ctx.restore();
      } else {
        this.drawFloorRectTelegraph(ctx, e.x, e.y, tx, ty, 13, prog);
      }
    }

    const activeBoss = snapshot.active_stage_boss || snapshot.boss;
    if (activeBoss?.telegraph_target) {
      const [tx, ty] = activeBoss.telegraph_target;
      const prog = Math.max(0.05, Math.min(1, activeBoss.telegraph_progress || 0.5));
      this.drawFloorRectTelegraph(ctx, activeBoss.x, activeBoss.y, tx, ty, 22, prog);
    }

    if (snapshot.prism_field) {
      const pf = snapshot.prism_field;
      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      const grad = ctx.createRadialGradient(pf.x, pf.y, 4, pf.x, pf.y, pf.radius);
      grad.addColorStop(0, 'rgba(192, 132, 252, 0.18)');
      grad.addColorStop(0.75, 'rgba(168, 85, 247, 0.34)');
      grad.addColorStop(1, 'rgba(56, 189, 248, 0.55)');
      ctx.fillStyle = grad;
      ctx.beginPath(); ctx.arc(pf.x, pf.y, pf.radius, 0, Math.PI * 2); ctx.fill();

      ctx.strokeStyle = '#f3e8ff';
      ctx.lineWidth = 2;
      ctx.beginPath(); ctx.arc(pf.x, pf.y, pf.radius, 0, Math.PI * 2); ctx.stroke();
      ctx.strokeStyle = 'rgba(125, 211, 252, 0.9)';
      ctx.setLineDash([5, 4]);
      ctx.beginPath(); ctx.arc(pf.x, pf.y, pf.radius * 0.76, -t * 2.4, -t * 2.4 + Math.PI * 2); ctx.stroke();
      ctx.setLineDash([]);

      ctx.translate(pf.x, pf.y);
      ctx.rotate(t * 1.4);
      ctx.strokeStyle = 'rgba(216, 180, 254, 0.85)';
      ctx.lineWidth = 1.4;
      ctx.beginPath();
      for (let i = 0; i < 6; i++) {
        const a = (i * Math.PI) / 3;
        const rx = Math.cos(a) * pf.radius * 0.6;
        const ry = Math.sin(a) * pf.radius * 0.6;
        if (i === 0) ctx.moveTo(rx, ry);
        else ctx.lineTo(rx, ry);
      }
      ctx.closePath();
      ctx.stroke();
      ctx.restore();
    }

    if (snapshot.cone_fx) {
      const cf = snapshot.cone_fx;
      const ang = Math.atan2(cf.dir_y, cf.dir_x);
      const half = (cf.half_angle_deg * Math.PI) / 180;
      const alpha = Math.min(0.95, cf.life_s * 3.0);
      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      const fg = ctx.createRadialGradient(cf.origin_x, cf.origin_y, 6, cf.origin_x, cf.origin_y, cf.range);
      fg.addColorStop(0, `rgba(254, 240, 138, ${alpha})`);
      fg.addColorStop(0.55, `rgba(249, 115, 22, ${alpha * 0.92})`);
      fg.addColorStop(1, 'rgba(220, 38, 38, 0)');
      ctx.fillStyle = fg;
      ctx.beginPath();
      ctx.moveTo(cf.origin_x, cf.origin_y);
      ctx.arc(cf.origin_x, cf.origin_y, cf.range, ang - half, ang + half);
      ctx.closePath();
      ctx.fill();

      // Blazing chain-whip arcs sweeping through cone
      for (let r = 0.55; r <= 0.95; r += 0.2) {
        ctx.strokeStyle = `rgba(254, 215, 170, ${alpha * 0.9})`;
        ctx.lineWidth = r > 0.8 ? 3.5 : 2;
        ctx.beginPath();
        ctx.arc(cf.origin_x, cf.origin_y, cf.range * r, ang - half, ang + half);
        ctx.stroke();
      }
      ctx.restore();
    }
  }

  drawFloorRectTelegraph(ctx, x1, y1, x2, y2, width, prog) {
    const dx = x2 - x1, dy = y2 - y1;
    const len = Math.hypot(dx, dy) || 1;
    const ang = Math.atan2(dy, dx);
    ctx.save();
    ctx.translate(x1, y1);
    ctx.rotate(ang);
    ctx.fillStyle = 'rgba(239, 68, 68, 0.16)';
    ctx.fillRect(0, -width * 0.5, len, width);
    ctx.fillStyle = 'rgba(239, 68, 68, 0.36)';
    ctx.fillRect(0, -width * 0.5, len * prog, width);
    ctx.strokeStyle = '#f87171';
    ctx.lineWidth = 1.2;
    ctx.strokeRect(0, -width * 0.5, len, width);
    ctx.restore();
  }

  drawObjectiveWayfinder(ctx, snapshot, t) {
    const p = snapshot.player;
    const st = snapshot.stage_index;
    let target = null;
    let col = '#fbbf24';

    if (st === 0) {
      if (snapshot.active_stage_boss) {
        target = { x: snapshot.active_stage_boss.x, y: snapshot.active_stage_boss.y };
      } else {
        target = { x: 60 * TILE, y: 21.5 * TILE };
        col = '#38bdf8';
      }
    } else if (st === 1) {
      if (!snapshot.axe_pinned && p.x < 75 * TILE) {
        const gear = snapshot.mechanisms?.find((m) => m.kind === 'rune_gear');
        if (gear) target = { x: gear.x, y: gear.y };
      } else if (!snapshot.serpent_summoned) {
        target = { x: 81 * TILE, y: 21 * TILE };
      } else if (snapshot.active_stage_boss) {
        target = { x: snapshot.active_stage_boss.x, y: snapshot.active_stage_boss.y };
      } else {
        target = { x: 120 * TILE, y: 21.5 * TILE };
        col = '#38bdf8';
      }
    } else if (st === 2) {
      const rune3 = snapshot.runes_on_ground?.find((r) => r.id === 3 && !r.collected);
      if (rune3 && (snapshot.runes_mask & 0b1000) === 0) {
        target = { x: rune3.x, y: rune3.y };
      } else if (!snapshot.bridge_open) {
        const altar = snapshot.props?.find((pr) => pr.kind === 'bifrost_altar');
        target = altar ? { x: altar.x, y: altar.y } : { x: 144.5 * TILE, y: 21.5 * TILE };
        col = '#c084fc';
      } else if (snapshot.active_stage_boss) {
        target = { x: snapshot.active_stage_boss.x, y: snapshot.active_stage_boss.y };
      } else {
        target = { x: 180 * TILE, y: 21.5 * TILE };
        col = '#38bdf8';
      }
    } else if (st === 3 && snapshot.boss) {
      target = { x: snapshot.boss.x, y: snapshot.boss.y };
    }

    if (!target) return;
    const dx = target.x - p.x, dy = target.y - p.y;
    const dist = Math.hypot(dx, dy);
    if (dist < 72) return;

    const ang = Math.atan2(dy, dx);
    const pulse = 0.52 + 0.25 * Math.sin(t * 5);
    const cx = p.x + Math.cos(ang) * 23;
    const cy = p.y + 4 + Math.sin(ang) * 16;
    ctx.save();
    ctx.translate(cx, cy);
    ctx.rotate(ang);
    ctx.globalAlpha = pulse;
    ctx.fillStyle = col;
    ctx.beginPath();
    ctx.moveTo(5, 0);
    ctx.lineTo(-3, -3.5);
    ctx.lineTo(-1, 0);
    ctx.lineTo(-3, 3.5);
    ctx.closePath();
    ctx.fill();
    ctx.restore();
  }

  drawSortedEntities(ctx, snapshot, t) {
    const drawList = [];

    // Auto-populated large biome boundary clusters on thick wall plateaus (only visible camera slice)
    if (this.autoBoundaryLandmarks) {
      for (const lm of this.autoBoundaryLandmarks) {
        if (lm.x < this.cameraX - 72 || lm.x > this.cameraX + LOGICAL_W + 72) continue;
        if (lm.y < this.cameraY - 72 || lm.y > this.cameraY + LOGICAL_H + 96) continue;
        drawList.push({ y: lm.y, draw: () => this.drawProp(ctx, lm, snapshot, t) });
      }
    }

    for (const p of snapshot.props) {
      if (p.kind === 'jormungandr_head' && !snapshot.serpent_summoned) continue;
      if ((p.kind === 'crate' || p.kind === 'urn' || p.kind === 'astral_urn' || p.kind === 'valhalla_urn' || p.kind === 'barrel' || p.kind === 'ice_crystal' || p.kind === 'fire_crystal') && !p.intact) continue;
      drawList.push({ y: p.y, draw: () => this.drawProp(ctx, p, snapshot, t) });
    }

    for (const m of (snapshot.mechanisms || [])) {
      if (m.kind === 'hel_bramble' && !m.active) continue;
      drawList.push({ y: m.y, draw: () => this.drawMechanism(ctx, m, snapshot, t) });
    }

    for (const pk of (snapshot.pickups || [])) {
      drawList.push({ y: pk.y, draw: () => this.drawPickup(ctx, pk, t) });
    }

    for (const r of (snapshot.runes_on_ground || [])) {
      if (r.collected) continue;
      if ((r.id === 1 || r.id === 2) && (snapshot.boss_cleared_mask & (1 << (r.id - 1))) === 0) continue;
      drawList.push({ y: r.y, draw: () => this.drawRunePickup(ctx, r, t) });
    }

    for (const e of snapshot.enemies) {
      drawList.push({ y: e.y, draw: () => this.drawEnemy(ctx, e, t) });
    }

    if (snapshot.active_stage_boss) {
      const sb = snapshot.active_stage_boss;
      drawList.push({ y: sb.y, draw: () => this.drawStageBoss(ctx, sb, t) });
    }

    if (snapshot.boss) {
      const vb = snapshot.boss;
      drawList.push({ y: vb.y, draw: () => this.drawValkyrieBoss(ctx, vb, t) });
    }

    drawList.push({ y: snapshot.player.y, draw: () => this.drawKratos(ctx, snapshot, t) });

    drawList.sort((a, b) => a.y - b.y);
    for (const item of drawList) item.draw();
  }

  drawCenteredSprite(ctx, key, x, y, scale = 1, flipX = false, fallbackColor = '#94a3b8', r = 10, hitFlash = false) {
    if (this.spriteReady(key)) {
      const img = this.sprites[key];
      const w = img.naturalWidth * scale;
      const h = img.naturalHeight * scale;
      ctx.save();
      ctx.translate(Math.round(x), Math.round(y));
      if (flipX) ctx.scale(-1, 1);
      if (hitFlash) {
        const fw = img.naturalWidth;
        const fh = img.naturalHeight;
        const fc = this.flashCtx;
        fc.clearRect(0, 0, 128, 128);
        fc.globalCompositeOperation = 'source-over';
        fc.drawImage(img, 0, 0);
        fc.globalCompositeOperation = 'source-atop';
        fc.fillStyle = '#ffffff';
        fc.fillRect(0, 0, fw, fh);
        ctx.drawImage(this.flashCanvas, 0, 0, fw, fh, -w * 0.5, -h * 0.65, w, h);
      } else {
        ctx.drawImage(img, -w * 0.5, -h * 0.65, w, h);
      }
      ctx.restore();
    } else {
      ctx.fillStyle = hitFlash ? '#ffffff' : fallbackColor;
      ctx.fillRect(x - r, y - r, r * 2, r * 2);
    }
  }

  drawProp(ctx, p, snapshot, t) {
    if (p.kind === 'jormungandr_head') {
      const bob = Math.sin(t * 1.5) * 3.5;
      ctx.strokeStyle = 'rgba(125, 211, 252, 0.35)';
      ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.ellipse(p.x, p.y + 24, 44 + Math.sin(t * 2) * 4, 12, 0, 0, Math.PI * 2); ctx.stroke();
      this.drawCenteredSprite(ctx, 'jormungandr', p.x, p.y + bob, 1.05, false, '#38bdf8', 32);
      return;
    }

    // Ground contact shadow under every physical world prop!
    const isLargeLandmark = p.kind === 'pine_cluster_large'
      || p.kind === 'glacier_outcrop_large'
      || p.kind === 'moss_cliff_large'
      || p.kind === 'astral_monolith_large'
      || p.kind === 'valhalla_pillar_large';
    const isSmall = p.kind === 'small_pine' || p.kind === 'small_crystal' || p.kind === 'crate' || p.kind === 'urn' || p.kind === 'astral_urn' || p.kind === 'valhalla_urn' || p.kind === 'barrel';
    ctx.fillStyle = isLargeLandmark ? 'rgba(2, 6, 23, 0.50)' : 'rgba(2, 6, 23, 0.44)';
    ctx.beginPath();
    ctx.ellipse(p.x, p.y + 5, isLargeLandmark ? 24 : (isSmall ? 6.5 : 11), isLargeLandmark ? 9 : (isSmall ? 3 : 5), 0, 0, Math.PI * 2);
    ctx.fill();

    // 2.5D Canopy occlusion fade when Kratos walks behind tall pine groves or monument landmarks
    const pl = snapshot.player;
    const behindCanopy = (p.kind === 'frost_pine' || isLargeLandmark)
      && pl.y < p.y - 4
      && Math.abs(pl.x - p.x) < (isLargeLandmark ? 38 : 22)
      && (p.y - pl.y) < (isLargeLandmark ? 72 : 46);

    if (isLargeLandmark) {
      ctx.save();
      if (behindCanopy) ctx.globalAlpha = 0.44;
      if (p.kind === 'pine_cluster_large') {
        ctx.translate(p.x, p.y + 6);
        ctx.transform(1, 0, Math.sin(t * 1.4 + p.id) * 0.018, 1, 0, 0);
        this.drawCenteredSprite(ctx, p.kind, 0, -4, 0.86);
      } else {
        this.drawCenteredSprite(ctx, p.kind, p.x, p.y + 2, 0.84);
      }
      ctx.restore();
      return;
    }
    if (p.kind === 'moss_boulder' || p.kind === 'astral_urn' || p.kind === 'valhalla_urn') {
      this.drawCenteredSprite(ctx, p.kind, p.x, p.y, p.kind === 'moss_boulder' ? 0.82 : 0.78);
      return;
    }

    if (p.kind === 'blue_torch' || p.kind === 'brazier') {
      const isBlue = p.kind === 'blue_torch' || snapshot.boss?.eigen_shield_active;
      const glowR = 38 + Math.sin(t * 9 + p.id) * 4;
      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      const g = ctx.createRadialGradient(p.x, p.y - 6, 2, p.x, p.y - 6, glowR);
      g.addColorStop(0, isBlue ? 'rgba(56, 189, 248, 0.45)' : 'rgba(251, 146, 60, 0.48)');
      g.addColorStop(1, 'rgba(0, 0, 0, 0)');
      ctx.fillStyle = g;
      ctx.beginPath(); ctx.arc(p.x, p.y - 6, glowR, 0, Math.PI * 2); ctx.fill();
      ctx.restore();
      this.drawCenteredSprite(ctx, p.kind, p.x, p.y, p.kind === 'brazier' ? 1.15 : 0.95);
      const flicker = Math.sin(t * 18 + p.id) * 1.6;
      ctx.fillStyle = isBlue ? '#bae6fd' : '#fef08a';
      ctx.beginPath();
      ctx.arc(p.x + flicker * 0.4, p.y - 14 - Math.abs(flicker), 2.5, 0, Math.PI * 2);
      ctx.fill();
      return;
    }
    if (p.kind === 'frost_pine' || p.kind === 'small_pine') {
      const sc = p.kind === 'frost_pine' ? 1.45 : 0.72;
      ctx.save();
      if (behindCanopy) ctx.globalAlpha = 0.46;
      ctx.translate(p.x, p.y + 5);
      ctx.transform(1, 0, Math.sin(t * 1.6 + p.id) * 0.025, 1, 0, 0);
      this.drawCenteredSprite(ctx, 'frost_pine', 0, -4 * sc, sc);
      ctx.restore();
      return;
    }
    if (p.kind === 'small_crystal') {
      this.drawCenteredSprite(ctx, 'ice_crystal', p.x, p.y, 0.55);
      return;
    }
    if (this.propSprites[p.kind]) {
      const img = this.propSprites[p.kind];
      ctx.save();
      if (behindCanopy) ctx.globalAlpha = 0.48;
      ctx.drawImage(img, Math.round(p.x - img.width * 0.5), Math.round(p.y - img.height * 0.86));
      ctx.restore();
      return;
    }
    if (p.kind === 'einherjar_statue') {
      this.drawCenteredSprite(ctx, 'pillar_intact', p.x, p.y, 1.45);
      ctx.fillStyle = 'rgba(250, 204, 21, 0.55)';
      ctx.fillRect(p.x - 2, p.y - 24, 4, 4);
      return;
    }
    if (p.kind === 'stone_pillar') {
      this.drawCenteredSprite(ctx, p.intact ? 'pillar_intact' : 'pillar_cracked', p.x, p.y, 1.35);
      return;
    }
    if (p.kind === 'crystal_receptor') {
      this.drawCenteredSprite(ctx, 'ice_crystal', p.x, p.y, 1.15);
      return;
    }
    const scaleMap = {
      ice_crystal: 1.0,
      crate: 0.78,
      gjallarhorn: 1.2,
      bifrost_altar: 1.25,
    };
    const keyMap = {
      ice_crystal: 'ice_crystal',
      crate: 'crate',
      gjallarhorn: 'gjallarhorn',
      bifrost_altar: 'bifrost_altar',
    };
    this.drawCenteredSprite(ctx, keyMap[p.kind] || 'crate', p.x, p.y, scaleMap[p.kind] || 0.9);
  }

  drawPickup(ctx, pk, t) {
    const bob = Math.sin(t * 4.5 + pk.id) * 2;
    const isHp = pk.kind === 'healthstone';
    ctx.fillStyle = isHp ? 'rgba(74, 222, 128, 0.38)' : 'rgba(251, 146, 60, 0.38)';
    ctx.beginPath(); ctx.arc(pk.x, pk.y - 3 + bob, 8.5, 0, Math.PI * 2); ctx.fill();
    ctx.fillStyle = isHp ? '#22c55e' : '#f97316';
    ctx.beginPath();
    ctx.moveTo(pk.x, pk.y - 8 + bob);
    ctx.lineTo(pk.x + 4, pk.y - 3 + bob);
    ctx.lineTo(pk.x, pk.y + 2 + bob);
    ctx.lineTo(pk.x - 4, pk.y - 3 + bob);
    ctx.closePath();
    ctx.fill();
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(pk.x - 1, pk.y - 5 + bob, 2, 2);
  }

  drawMechanism(ctx, m, snapshot, t) {
    if (m.kind === 'rune_gear') {
      this.drawCenteredSprite(ctx, 'rune_gear', m.x, m.y, 0.85, false, '#d97706', 12);
      if (snapshot.axe_pinned && m.active) {
        ctx.save();
        ctx.translate(m.x, m.y - 4);
        ctx.rotate(-0.45);
        this.drawCenteredSprite(ctx, 'leviathan_axe', 0, 0, 0.85, false, '#38bdf8', 8);
        ctx.restore();
      }
    } else if (m.kind === 'hel_bramble') {
      this.drawCenteredSprite(ctx, 'hel_bramble', m.x, m.y, 0.9, false, '#38bdf8', 14);
    } else if (m.kind === 'nornir_chest') {
      this.drawCenteredSprite(ctx, 'nornir_chest', m.x, m.y, 0.88, false, '#fbbf24', 12);
      if (m.active) {
        ctx.fillStyle = 'rgba(52, 211, 153, 0.35)';
        ctx.beginPath(); ctx.arc(m.x, m.y - 6, 16, 0, Math.PI * 2); ctx.fill();
      }
    } else if (m.kind === 'rune_bell') {
      const pulse = m.active ? 1.05 + Math.sin(t * 10) * 0.08 : 0.75;
      if (m.active) {
        ctx.fillStyle = 'rgba(56, 189, 248, 0.35)';
        ctx.beginPath(); ctx.arc(m.x, m.y - 4, 15, 0, Math.PI * 2); ctx.fill();
      }
      this.drawCenteredSprite(ctx, 'rune_stone', m.x, m.y, pulse, false, '#38bdf8', 8);
    }
  }

  drawRunePickup(ctx, r, t) {
    const bob = Math.sin(t * 3.5 + r.id) * 3;
    ctx.fillStyle = 'rgba(250, 204, 21, 0.32)';
    ctx.beginPath(); ctx.arc(r.x, r.y + bob - 4, 16, 0, Math.PI * 2); ctx.fill();
    this.drawCenteredSprite(ctx, 'rune_stone', r.x, r.y + bob, 0.9, false, '#fde047', 9);
  }

  drawStatusAuras(ctx, x, y, radius, unit, t) {
    ctx.fillStyle = 'rgba(2, 6, 23, 0.48)';
    ctx.beginPath(); ctx.ellipse(x, y + 6, radius, radius * 0.45, 0, 0, Math.PI * 2); ctx.fill();

    if (unit.slowed) {
      ctx.strokeStyle = '#38bdf8';
      ctx.lineWidth = 1.6;
      ctx.beginPath(); ctx.arc(x, y + 2, radius + 4, 0, Math.PI * 2); ctx.stroke();
    }
    if (unit.burning) {
      ctx.fillStyle = `rgba(249, 115, 22, ${(0.24 + 0.1 * Math.sin(t * 12)).toFixed(2)})`;
      ctx.beginPath(); ctx.arc(x, y - 2, radius + 5, 0, Math.PI * 2); ctx.fill();
    }
    if (unit.stunned) {
      ctx.fillStyle = '#fde047';
      ctx.font = 'bold 7px monospace';
      ctx.fillText('★ STUN', x - 14, y - radius - 16);
    }
  }

  drawMiniHpBar(ctx, x, y, w, hp, maxHp, color = '#ef4444') {
    const pct = Math.max(0, Math.min(1, hp / Math.max(1, maxHp)));
    ctx.fillStyle = '#090d16';
    ctx.fillRect(x - w * 0.5, y, w, 3.5);
    ctx.fillStyle = color;
    ctx.fillRect(x - w * 0.5, y, w * pct, 3.5);
  }

  drawEnemy(ctx, e, t) {
    this.drawStatusAuras(ctx, e.x, e.y, 10, e, t);
    if (e.kind === 'wisp') {
      const st = Math.floor(e.x / (STAGE_COLS * TILE));
      const wCols = ['rgba(56,189,248,0.38)', 'rgba(52,211,153,0.38)', 'rgba(192,132,252,0.42)', 'rgba(251,191,36,0.42)'];
      const bob = Math.sin(t * 4.2 + e.id) * 2.2;
      ctx.fillStyle = wCols[st] || wCols[0];
      ctx.beginPath(); ctx.arc(e.x, e.y - 4 + bob, 11, 0, Math.PI * 2); ctx.fill();
      this.drawCenteredSprite(ctx, 'wisp', e.x, e.y + bob, 0.84, e.facing_x < 0, '#38bdf8', 9, Boolean(e.hit_flash));
    } else if (e.kind === 'einherjar') {
      const bob = Math.sin(t * 7 + e.id) * 0.9;
      const key = this.spriteReady('einherjar') ? 'einherjar' : 'draugr';
      this.drawCenteredSprite(ctx, key, e.x, e.y + bob, 0.86, e.facing_x < 0, '#fbbf24', 11, Boolean(e.hit_flash));
    } else {
      const bob = Math.sin(t * 6.5 + e.id) * 0.8;
      this.drawCenteredSprite(ctx, 'draugr', e.x, e.y + bob, 0.82, e.facing_x < 0, '#64748b', 10, Boolean(e.hit_flash));
    }
    this.drawMiniHpBar(ctx, e.x, e.y - 25, 24, e.hp, e.max_hp);
  }

  drawStageBoss(ctx, sb, t) {
    this.drawStatusAuras(ctx, sb.x, sb.y, 18, sb, t);
    if (sb.core_open) {
      ctx.fillStyle = 'rgba(56, 189, 248, 0.38)';
      ctx.beginPath(); ctx.arc(sb.x, sb.y - 8, 22 + Math.sin(t * 10) * 3, 0, Math.PI * 2); ctx.fill();
    }
    const bob = sb.stunned ? 0 : Math.sin(t * 3.0 + sb.stage) * (sb.stage === 2 ? 2.4 : 1.3);
    const flip = (sb.facing_x || -1) > 0;
    this.drawCenteredSprite(ctx, sb.kind, sb.x, sb.y + bob, 0.94, flip, '#dc2626', 18, Boolean(sb.hit_flash));
    this.drawMiniHpBar(ctx, sb.x, sb.y - 38, 44, sb.hp, sb.max_hp, sb.core_open ? '#38bdf8' : '#f97316');
  }

  drawValkyrieBoss(ctx, vb, t) {
    this.drawStatusAuras(ctx, vb.x, vb.y, 20, vb, t);
    const hover = vb.stunned ? 0 : Math.sin(t * 3.8) * 2.6;
    const flip = (vb.facing_x || -1) > 0;
    this.drawCenteredSprite(ctx, 'valkyrie_boss', vb.x, vb.y + hover, 0.96, flip, '#fbbf24', 20, Boolean(vb.hit_flash));
    if (vb.eigen_shield_active) {
      ctx.save();
      ctx.strokeStyle = '#fde047';
      ctx.lineWidth = 2;
      ctx.beginPath();
      for (let i = 0; i < 6; i++) {
        const a = (i * Math.PI) / 3 + t * 1.4;
        const px = vb.x + Math.cos(a) * 26;
        const py = vb.y - 6 + hover + Math.sin(a) * 26;
        if (i === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      }
      ctx.closePath();
      ctx.stroke();
      ctx.restore();
    }
    this.drawMiniHpBar(ctx, vb.x, vb.y - 43, 48, vb.hp, vb.max_hp, vb.eigen_shield_active ? '#fde047' : '#ef4444');
  }

  drawKratos(ctx, snapshot, t) {
    const p = snapshot.player;
    const speed = Math.hypot(p.vx, p.vy);
    const aimAng = Math.atan2(p.aim_y - p.y, p.aim_x - p.x);
    const flip = Math.cos(aimAng) < 0;

    for (let i = 0; i < this.dashTrail.length; i++) {
      const tr = this.dashTrail[i];
      const alpha = ((i + 1) / (this.dashTrail.length + 1)) * 0.38;
      ctx.save();
      ctx.globalAlpha = alpha;
      ctx.translate(Math.round(tr.x), Math.round(tr.y));
      ctx.transform(1, 0, tr.vx >= 0 ? -0.24 : 0.24, 1, 0, 0);
      this.drawCenteredSprite(ctx, 'kratos_dash', 0, 0, 0.85, flip, '#dc2626', 10);
      ctx.restore();
    }

    ctx.fillStyle = 'rgba(2, 6, 23, 0.52)';
    ctx.beginPath(); ctx.ellipse(p.x, p.y + 7, 10, 4.5, 0, 0, Math.PI * 2); ctx.fill();

    // Blazing Spartan Rage crimson-gold battle aura when X is active!
    if (p.spartan_rage) {
      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      const rg = ctx.createRadialGradient(p.x, p.y - 4, 3, p.x, p.y - 4, 24 + Math.sin(t * 14) * 3);
      rg.addColorStop(0, 'rgba(254, 240, 138, 0.45)');
      rg.addColorStop(0.55, 'rgba(239, 68, 68, 0.42)');
      rg.addColorStop(1, 'rgba(220, 38, 38, 0)');
      ctx.fillStyle = rg;
      ctx.beginPath(); ctx.arc(p.x, p.y - 4, 27, 0, Math.PI * 2); ctx.fill();
      ctx.restore();
    }

    const sprKey = p.dashing
      ? 'kratos_dash'
      : (speed > 18 && Math.floor(t * 9) % 2 === 0 ? 'kratos_walk' : 'kratos_idle');
    const shearX = p.dashing ? (p.vx >= 0 ? -0.22 : 0.22) : p.vx / 900;
    const bobY = !p.dashing && speed > 18 ? Math.sin(t * 18) * 1.2 : 0;

    ctx.save();
    ctx.translate(Math.round(p.x), Math.round(p.y + bobY));
    ctx.transform(1, 0, shearX, 1, 0, 0);
    this.drawCenteredSprite(ctx, sprKey, 0, 0, 0.85, flip, '#e2e8f0', 10);
    ctx.restore();

    if (p.parrying) {
      ctx.save();
      ctx.strokeStyle = '#fde047';
      ctx.lineWidth = 3;
      ctx.beginPath();
      ctx.arc(p.x, p.y - 2, 18, aimAng - 1.15, aimAng + 1.15);
      ctx.stroke();
      ctx.strokeStyle = 'rgba(125, 211, 252, 0.85)';
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.arc(p.x, p.y - 2, 21, aimAng - 1.0, aimAng + 1.0);
      ctx.stroke();
      ctx.restore();
    }

    // Dynamic weapon swing arc during slash_fx!
    let swingOffset = 0;
    if (snapshot.slash_fx) {
      const sf = snapshot.slash_fx;
      const prog = 1 - Math.min(1, sf.life_s / 0.2);
      swingOffset = sf.swing_dir * (prog - 0.5) * 2.1;
    }

    if (p.axe_in_hand) {
      const wAng = aimAng + swingOffset;
      const hx = p.x + Math.cos(wAng) * 12;
      const hy = p.y - 3 + Math.sin(wAng) * 10;
      ctx.save();
      ctx.translate(hx, hy);
      ctx.rotate(wAng + Math.PI * 0.35);
      this.drawCenteredSprite(ctx, 'leviathan_axe', 0, 0, 0.74, false, '#38bdf8', 5);
      ctx.restore();
    } else {
      const sx = p.x + Math.cos(aimAng) * 9;
      const sy = p.y - 2 + Math.sin(aimAng) * 7;
      this.drawCenteredSprite(ctx, 'guardian_shield', sx, sy, 0.58, false, '#fbbf24', 5);
    }
  }

  drawProjectilesAndParticles(ctx, snapshot, t) {
    // 1. True Tapered Crescent Blade Smear (Sephiria / Hades polygon crescent, NOT a uniform tube!)
    if (snapshot.slash_fx) {
      const sf = snapshot.slash_fx;
      const ang = Math.atan2(sf.dir_y, sf.dir_x);
      const half = (sf.half_angle_deg * Math.PI) / 180;
      const isFinisher = sf.combo_step === 3;
      const alpha = Math.min(1, sf.life_s * 6.5);
      const outerR = sf.radius * (isFinisher ? 1.02 : 0.94);
      const innerR = outerR * (isFinisher ? 0.62 : 0.68);
      const eccentric = outerR * 0.24;

      const isRage = snapshot.player.spartan_rage;
      const isEitr = snapshot.weapon_upgraded && snapshot.player.axe_in_hand;
      const outerCol = isRage
        ? `rgba(239, 68, 68, ${alpha})`
        : (!snapshot.player.axe_in_hand
            ? `rgba(251, 191, 36, ${alpha})`
            : (isEitr ? `rgba(52, 211, 153, ${alpha})` : `rgba(56, 189, 248, ${alpha})`));
      const coreCol = isRage
        ? `rgba(254, 240, 138, ${alpha})`
        : (isEitr ? `rgba(209, 250, 229, ${alpha})` : `rgba(240, 249, 255, ${alpha})`);

      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      ctx.translate(sf.origin_x, sf.origin_y - 2);

      // Outer glowing crescent body tapering smoothly to razor tips at ang - half & ang + half
      ctx.fillStyle = outerCol;
      ctx.beginPath();
      ctx.arc(0, 0, outerR, ang - half, ang + half, false);
      ctx.arc(-Math.cos(ang) * eccentric, -Math.sin(ang) * eccentric, innerR, ang + half, ang - half, true);
      ctx.closePath();
      ctx.fill();

      // Inner blazing hot blade edge crescent
      ctx.fillStyle = coreCol;
      ctx.beginPath();
      ctx.arc(0, 0, outerR * 0.96, ang - half * 0.82, ang + half * 0.82, false);
      ctx.arc(-Math.cos(ang) * (eccentric * 0.65), -Math.sin(ang) * (eccentric * 0.65), outerR * 0.80, ang + half * 0.82, ang - half * 0.82, true);
      ctx.closePath();
      ctx.fill();
      ctx.restore();
    }

    // Living world orbiting fireflies / frost wisps
    ctx.save();
    ctx.globalCompositeOperation = 'lighter';
    for (const w of this.wisps) {
      const wx = w.bx + Math.sin(t * 1.1 + w.phase) * 18;
      const wy = w.by + Math.cos(t * 0.85 + w.phase) * 12;
      const wa = 0.28 + 0.25 * Math.sin(t * 3.2 + w.phase);
      ctx.fillStyle = w.col;
      ctx.globalAlpha = wa;
      ctx.fillRect(wx - 1.5, wy - 1.5, 3, 3);
    }
    ctx.restore();

    // 2. Spinning Thrown Leviathan Axe
    if (snapshot.axe_projectile && !snapshot.axe_pinned) {
      const a = snapshot.axe_projectile;
      const glowCol = a.transformed
        ? 'rgba(232, 121, 249, 0.45)'
        : (a.eitr_imbued ? 'rgba(52, 211, 153, 0.45)' : 'rgba(56, 189, 248, 0.40)');
      ctx.fillStyle = glowCol;
      ctx.beginPath(); ctx.arc(a.x, a.y, 14, 0, Math.PI * 2); ctx.fill();

      ctx.save();
      ctx.translate(a.x, a.y);
      ctx.rotate(t * 22);
      this.drawCenteredSprite(ctx, 'leviathan_axe', 0, 0, a.transformed ? 0.95 : 0.8, false, '#38bdf8', 7);
      ctx.restore();
    }

    // 3. Enemy & Frost Ancient Projectiles
    for (const pr of snapshot.enemy_projectiles) {
      const isBeam = pr.kind === 'ancient_beam';
      ctx.fillStyle = pr.transformed ? '#c084fc' : (isBeam ? '#38bdf8' : '#fb7185');
      ctx.beginPath(); ctx.arc(pr.x, pr.y, isBeam ? 5.5 : 4, 0, Math.PI * 2); ctx.fill();
      ctx.fillStyle = '#ffffff';
      ctx.beginPath(); ctx.arc(pr.x, pr.y, 2, 0, Math.PI * 2); ctx.fill();
    }

    // 4. Burst & Trail Particles
    for (const pt of this.particles) {
      const a = Math.max(0, pt.life / pt.maxLife);
      ctx.globalAlpha = a;
      ctx.fillStyle = pt.color;
      ctx.fillRect(pt.x - pt.size * 0.5, pt.y - pt.size * 0.5, pt.size, pt.size);
    }
    ctx.globalAlpha = 1;

    // 5. Ultimate R Shockwave Ring
    if (snapshot.fx?.shockwave_origin) {
      const [ox, oy] = snapshot.fx.shockwave_origin;
      const prog = snapshot.fx.shockwave_progress;
      ctx.strokeStyle = `rgba(253, 224, 71, ${(1 - prog).toFixed(2)})`;
      ctx.lineWidth = 3;
      ctx.beginPath(); ctx.arc(ox, oy, 12 + prog * 130, 0, Math.PI * 2); ctx.stroke();
    }

    // 6. Subtle Nordic Aim Crosshair at aimWorld
    const p = snapshot.player;
    ctx.save();
    ctx.strokeStyle = p.eigen_locked ? '#fde047' : 'rgba(226, 232, 240, 0.55)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.arc(p.aim_x, p.aim_y, p.eigen_locked ? 6 : 4.5, 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();

    // 7. Floating Combat Numbers with Pop-Scale Juice
    const seenTexts = new Set();
    for (let i = 0; i < snapshot.floating_texts.length; i++) {
      const ft = snapshot.floating_texts[i];
      const key = `${ft.text}|${Math.round(ft.x)}|${i}`;
      seenTexts.add(key);
      if (!this.floatAges.has(key)) this.floatAges.set(key, performance.now());
      const age = (performance.now() - this.floatAges.get(key)) / 1000;
      const pop = age < 0.14 ? 1.35 - (age / 0.14) * 0.35 : 1.0;
      const isCrit = ft.text.includes('PARRY') || ft.text.includes('FINISHER') || ft.text.includes('EIGEN');
      ctx.save();
      ctx.translate(Math.round(ft.x), Math.round(ft.y));
      ctx.scale(pop * (isCrit ? 1.18 : 1.0), pop * (isCrit ? 1.18 : 1.0));
      ctx.font = isCrit ? 'bold 8.5px sans-serif' : 'bold 7.5px monospace';
      ctx.textAlign = 'center';
      ctx.fillStyle = '#020617';
      ctx.fillText(ft.text, 1, 1);
      ctx.fillStyle = ft.color;
      ctx.fillText(ft.text, 0, 0);
      ctx.restore();
    }
    if (this.floatAges.size > 40) this.floatAges.clear();
  }

  drawDecals(ctx) {
    for (const d of this.decals) {
      const a = Math.min(0.65, (d.life / d.maxLife) * 0.7);
      ctx.save();
      ctx.globalAlpha = a;
      if (d.kind === 'scorch') {
        ctx.fillStyle = '#1c1917';
        ctx.beginPath(); ctx.ellipse(d.x, d.y, 16, 10, 0, 0, Math.PI * 2); ctx.fill();
        ctx.fillStyle = 'rgba(234, 88, 12, 0.45)';
        ctx.beginPath(); ctx.ellipse(d.x, d.y, 7, 4, 0, 0, Math.PI * 2); ctx.fill();
      } else if (d.kind === 'frost') {
        ctx.strokeStyle = '#bae6fd';
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.moveTo(d.x - 5, d.y - 2); ctx.lineTo(d.x + 5, d.y + 3);
        ctx.moveTo(d.x + 3, d.y - 4); ctx.lineTo(d.x - 3, d.y + 4);
        ctx.stroke();
      } else {
        ctx.fillStyle = d.kind === 'ice_crystal' ? '#38bdf8' : (d.kind === 'fire_crystal' ? '#ea580c' : '#78350f');
        ctx.fillRect(d.x - 6, d.y + 1, 4, 2.5);
        ctx.fillRect(d.x + 2, d.y - 2, 3.5, 2.5);
        ctx.fillRect(d.x - 2, d.y + 4, 5, 2);
      }
      ctx.restore();
    }
  }

  drawDeathAnims(ctx) {
    for (const da of this.deathAnims) {
      const prog = 1 - da.life / da.maxLife;
      const key = da.kind === 'wisp' ? 'wisp' : 'draugr';
      ctx.save();
      ctx.globalAlpha = Math.max(0, 1 - prog);
      ctx.translate(da.x, da.y + prog * 4);
      ctx.rotate(prog * (da.facing_x >= 0 ? -0.9 : 0.9));
      this.drawCenteredSprite(ctx, key, 0, 0, 0.82 * (1 - prog * 0.2), da.facing_x < 0, '#94a3b8', 8, prog < 0.25);
      ctx.restore();
    }
  }

  drawDiegeticInteractPrompt(ctx, snapshot, t) {
    const p = snapshot.player;
    const targets = [];
    if (snapshot.stage_index === 1 && !snapshot.serpent_summoned) {
      targets.push({ x: 81 * TILE, y: 21 * TILE, label: '[F] Tiup Tanduk' });
    }
    if (snapshot.stage_index === 2 && !snapshot.bridge_open) {
      const altar = snapshot.props?.find((pr) => pr.kind === 'bifrost_altar');
      targets.push({ x: altar ? altar.x : 144.5 * TILE, y: altar ? altar.y : 21.5 * TILE, label: '[F] Kartu Hitung Bifrost (Pause)' });
    }
    if (snapshot.stage_index === 3 && snapshot.boss?.eigen_shield_active) {
      targets.push({ x: p.x, y: p.y - 6, label: '[F] Kartu Analisis Vektor Eigen (Pause)' });
    }
    for (const tg of targets) {
      if (Math.hypot(p.x - tg.x, p.y - tg.y) <= 58) {
        const bob = Math.sin(t * 5) * 2;
        ctx.save();
        ctx.font = 'bold 7.5px sans-serif';
        const tw = ctx.measureText(tg.label).width + 10;
        ctx.fillStyle = 'rgba(9, 13, 24, 0.88)';
        ctx.fillRect(tg.x - tw * 0.5, tg.y - 34 + bob, tw, 13);
        ctx.strokeStyle = '#fbbf24';
        ctx.lineWidth = 1;
        ctx.strokeRect(tg.x - tw * 0.5, tg.y - 34 + bob, tw, 13);
        ctx.fillStyle = '#fef08a';
        ctx.textAlign = 'center';
        ctx.fillText(tg.label, tg.x, tg.y - 25 + bob);
        ctx.restore();
      }
    }
  }

  drawLightmapPass(ctx, snapshot, camX, camY) {
    const lc = this.lightCtx;
    const st = snapshot.stage_index;
    // Crisp biome-tinted atmosphere (never murky black!) so each realm's palette reads clearly
    const tints = [
      'rgba(12, 26, 44, 0.14)', // Stage 1 Helheim: crisp icy daylight
      'rgba(6, 24, 26, 0.16)',  // Stage 2 Lake of Nine: cool emerald mist
      'rgba(10, 8, 28, 0.22)',  // Stage 3 Bifrost: astral twilight contrast
      'rgba(20, 14, 10, 0.18)', // Stage 4 Valhalla: warm golden torchlit hall
    ];
    const darkness = tints[st] || tints[0];
    lc.globalCompositeOperation = 'source-over';
    lc.clearRect(0, 0, LOGICAL_W, LOGICAL_H);
    lc.fillStyle = darkness;
    lc.fillRect(0, 0, LOGICAL_W, LOGICAL_H);

    lc.globalCompositeOperation = 'destination-out';
    const punch = (wx, wy, r) => {
      const sx = wx - camX, sy = wy - camY;
      if (sx < -r || sy < -r || sx > LOGICAL_W + r || sy > LOGICAL_H + r) return;
      const g = lc.createRadialGradient(sx, sy, r * 0.12, sx, sy, r);
      g.addColorStop(0, 'rgba(0,0,0,1)');
      g.addColorStop(1, 'rgba(0,0,0,0)');
      lc.fillStyle = g;
      lc.beginPath(); lc.arc(sx, sy, r, 0, Math.PI * 2); lc.fill();
    };

    punch(snapshot.player.x, snapshot.player.y, 115);
    if (snapshot.axe_projectile) punch(snapshot.axe_projectile.x, snapshot.axe_projectile.y, 65);
    if (snapshot.prism_field) punch(snapshot.prism_field.x, snapshot.prism_field.y, snapshot.prism_field.radius * 1.5);
    if (snapshot.cone_fx) punch(snapshot.cone_fx.origin_x, snapshot.cone_fx.origin_y, 95);
    for (const p of snapshot.props) {
      if (!p.intact) continue;
      if (p.kind === 'blue_torch' || p.kind === 'brazier') punch(p.x, p.y - 6, 72);
      else if (p.kind === 'ice_crystal' || p.kind === 'fire_crystal' || p.kind === 'bifrost_altar') punch(p.x, p.y, 52);
    }

    ctx.save();
    ctx.drawImage(this.lightCanvas, 0, 0, LOGICAL_W, LOGICAL_H, 0, 0, VIEW_W, VIEW_H);
    ctx.restore();
  }

  drawMiniMap(ctx, snapshot) {
    if (!this.tiles) return;
    const st = snapshot.stage_index;
    const cStart = st * STAGE_COLS;
    const mw = 132, mh = 88;
    const mx = 14, my = 14;
    const cw = mw / STAGE_COLS, ch = mh / this.rows;

    ctx.save();
    ctx.fillStyle = 'rgba(7, 11, 22, 0.78)';
    ctx.fillRect(mx - 2, my - 2, mw + 4, mh + 4);
    ctx.strokeStyle = 'rgba(148, 163, 184, 0.45)';
    ctx.lineWidth = 1.5;
    ctx.strokeRect(mx - 2, my - 2, mw + 4, mh + 4);

    for (let r = 0; r < this.rows; r += 2) {
      for (let c = 0; c < STAGE_COLS; c += 2) {
        const code = this.tiles[r * this.cols + (cStart + c)];
        if (code === 3) ctx.fillStyle = '#334155';
        else if (code === 5 || code === 8) ctx.fillStyle = '#0f172a';
        else if (code === 1) ctx.fillStyle = '#38bdf8';
        else ctx.fillStyle = '#64748b';
        ctx.fillRect(mx + c * cw, my + r * ch, cw * 2 + 0.5, ch * 2 + 0.5);
      }
    }

    // Runes & Unlocked North/South Stage Portals on Mini-Map
    ctx.fillStyle = '#fde047';
    for (const r of (snapshot.runes_on_ground || [])) {
      if (r.collected) continue;
      const rc = r.x / TILE - cStart;
      if (rc >= 0 && rc < STAGE_COLS) {
        ctx.fillRect(mx + rc * cw - 2, my + (r.y / TILE) * ch - 2, 4, 4);
      }
    }
    // Highlight Single Exit BossGate on Mini-Map (East border of Stages 1-3)
    if (st < 3) {
      const gateOpen = (snapshot.boss_cleared_mask & (1 << st)) !== 0;
      ctx.fillStyle = gateOpen ? '#38bdf8' : '#f59e0b';
      ctx.fillRect(mx + mw - 3, my + 19 * ch, 3, 6 * ch);
    }
    // Enemies
    ctx.fillStyle = '#f87171';
    for (const e of snapshot.enemies) {
      const ec = e.x / TILE - cStart;
      if (ec >= 0 && ec < STAGE_COLS) {
        ctx.fillRect(mx + ec * cw - 1, my + (e.y / TILE) * ch - 1, 2.5, 2.5);
      }
    }
    // Boss
    const ab = snapshot.active_stage_boss || snapshot.boss;
    if (ab) {
      const bc = ab.x / TILE - cStart;
      if (bc >= 0 && bc < STAGE_COLS) {
        ctx.fillStyle = '#fb923c';
        ctx.fillRect(mx + bc * cw - 2.5, my + (ab.y / TILE) * ch - 2.5, 5, 5);
      }
    }
    // Player
    const pc = snapshot.player.x / TILE - cStart;
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(mx + pc * cw - 2.5, my + (snapshot.player.y / TILE) * ch - 2.5, 5, 5);
    ctx.restore();
  }

  drawVectorSightHologram(ctx, snapshot) {
    const p = snapshot.player;
    ctx.save();
    const gx0 = Math.floor((p.x - 140) / 32) * 32;
    const gy0 = Math.floor((p.y - 96) / 32) * 32;
    ctx.strokeStyle = 'rgba(56, 189, 248, 0.16)';
    ctx.lineWidth = 1;
    for (let x = gx0; x <= p.x + 140; x += 32) {
      ctx.beginPath(); ctx.moveTo(x, p.y - 96); ctx.lineTo(x, p.y + 96); ctx.stroke();
    }
    for (let y = gy0; y <= p.y + 96; y += 32) {
      ctx.beginPath(); ctx.moveTo(p.x - 140, y); ctx.lineTo(p.x + 140, y); ctx.stroke();
    }

    // Topic 1: Velocity Vector v + Wall Normal n & Orthogonal Projection proj_n(v) when near solid wall!
    const speed = Math.hypot(p.vx, p.vy);
    if (speed > 4) {
      this.drawArrow(ctx, p.x, p.y, p.x + p.vx * 0.35, p.y + p.vy * 0.35, '#34d399', 1.8);
      ctx.font = '7px monospace';
      ctx.fillStyle = '#6ee7b7';
      ctx.fillText(`v=(${p.vx.toFixed(0)},${p.vy.toFixed(0)}) | ||v||=${speed.toFixed(0)}`, p.x + 12, p.y + 18);
    }

    const pc = Math.floor(p.x / TILE), pr = Math.floor(p.y / TILE);
    const dirs = [[1, 0, -1, 0], [-1, 0, 1, 0], [0, 1, 0, -1], [0, -1, 0, 1]];
    for (const [dc, dr, nx, ny] of dirs) {
      if (this.isWall(pc + dc, pr + dr)) {
        const wx = (pc + (dc > 0 ? 1 : 0)) * TILE + (dc === 0 ? 8 : 0);
        const wy = (pr + (dr > 0 ? 1 : 0)) * TILE + (dr === 0 ? 8 : 0);
        this.drawArrow(ctx, wx, wy, wx + nx * 20, wy + ny * 20, '#f472b6', 1.5);
        ctx.font = '6.5px monospace';
        ctx.fillStyle = '#f9a8d4';
        ctx.fillText(`n=(${nx},${ny})`, wx + nx * 12 - 12, wy + ny * 12 - 4);
        if (speed > 6) {
          const dot = p.vx * nx + p.vy * ny;
          if (Math.abs(dot) > 3) {
            this.drawArrow(ctx, p.x, p.y, p.x + nx * dot * 0.35, p.y + ny * dot * 0.35, '#f87171', 1.5);
            ctx.fillStyle = '#fca5a5';
            ctx.fillText('proj_n(v)', p.x + nx * dot * 0.2, p.y + ny * dot * 0.2 - 4);
          }
        }
        break;
      }
    }

    // Topic 2: Dot-Product Cone W (+-36 deg) + Live Draugr FOV cos(theta) readout
    const adx = p.aim_x - p.x, ady = p.aim_y - p.y;
    const alen = Math.hypot(adx, ady) || 1;
    const ux = adx / alen, uy = ady / alen;
    const ang = Math.atan2(uy, ux);
    ctx.strokeStyle = 'rgba(251, 146, 60, 0.45)';
    ctx.setLineDash([3, 3]);
    ctx.beginPath();
    ctx.moveTo(p.x, p.y);
    ctx.arc(p.x, p.y, 76, ang - (36 * Math.PI) / 180, ang + (36 * Math.PI) / 180);
    ctx.closePath();
    ctx.stroke();
    ctx.setLineDash([]);

    for (const e of snapshot.enemies) {
      if (e.kind === 'wisp') continue;
      const dx = p.x - e.x, dy = p.y - e.y;
      const d = Math.hypot(dx, dy) || 1;
      if (d <= 145) {
        const cosT = (e.facing_x * dx + e.facing_y * dy) / d;
        ctx.font = '6.5px monospace';
        ctx.fillStyle = e.alerted ? '#f87171' : '#fde047';
        ctx.fillText(`f·d=${cosT.toFixed(2)}`, e.x - 16, e.y + 16);
      }
    }

    // Topic 4: Live Markov Transition Forecast above Active Boss
    if (snapshot.boss) {
      const vb = snapshot.boss;
      const pAtk = Math.round(vb.markov_next_attack_prob * 100);
      ctx.font = 'bold 7px monospace';
      ctx.fillStyle = '#c084fc';
      ctx.fillText(`Markov P(Dive)=${pAtk}% | P(Guard)=${100 - pAtk}%`, vb.x - 56, vb.y - 48);
    }

    // Topic 6: Prism Matrix Transformation label & Live Eigen Aiming Rays (v vs A*v)
    if (snapshot.prism_field) {
      const pf = snapshot.prism_field;
      ctx.font = 'bold 7px monospace';
      ctx.fillStyle = '#e879f9';
      ctx.fillText(`A=[[-1.35,0],[0,-1.35]] (Refleksi A·v)`, pf.x - 58, pf.y - pf.radius - 6);
    }

    const locked = p.eigen_locked;
    this.drawArrow(ctx, p.x, p.y, p.x + ux * 92, p.y + uy * 92, locked ? '#fde047' : '#38bdf8', locked ? 2.5 : 1.5);
    this.drawArrow(ctx, p.x, p.y, p.x + p.av_preview_x * 92, p.y + p.av_preview_y * 92, '#fbbf24', 1.5);

    ctx.font = 'bold 7.5px monospace';
    ctx.fillStyle = locked ? '#fde047' : '#7dd3fc';
    ctx.fillText(
      locked ? 'LOCK-ON VEKTOR EIGEN (A·v = λ·v) [TEKAN R!]' : 'Sinar Biru: v | Sinar Emas: A·v',
      p.x - 52,
      p.y - 26
    );
    ctx.restore();
  }

  drawArrow(ctx, x1, y1, x2, y2, color, width = 1.5) {
    const ang = Math.atan2(y2 - y1, x2 - x1);
    ctx.strokeStyle = color;
    ctx.fillStyle = color;
    ctx.lineWidth = width;
    ctx.beginPath(); ctx.moveTo(x1, y1); ctx.lineTo(x2, y2); ctx.stroke();
    ctx.beginPath();
    ctx.moveTo(x2, y2);
    ctx.lineTo(x2 - 6 * Math.cos(ang - 0.45), y2 - 6 * Math.sin(ang - 0.45));
    ctx.lineTo(x2 - 6 * Math.cos(ang + 0.45), y2 - 6 * Math.sin(ang + 0.45));
    ctx.closePath();
    ctx.fill();
  }

  drawForegroundAtmosphere(ctx, snapshot, t) {
    const st = snapshot.stage_index;
    for (const p of this.ambient) {
      const px = ((p.seed * 13 - t * p.speed * (st === 0 ? 1.5 : 0.5)) % VIEW_W + VIEW_W) % VIEW_W;
      const py = st >= 2
        ? ((p.seed * 7 - t * p.speed * 0.7) % VIEW_H + VIEW_H) % VIEW_H
        : ((p.seed * 7 + t * p.speed * 1.4) % VIEW_H + VIEW_H) % VIEW_H;
      ctx.fillStyle = st === 0
        ? 'rgba(226, 240, 255, 0.45)'
        : (st === 1 ? 'rgba(167, 243, 208, 0.25)' : (st === 2 ? 'rgba(192, 132, 252, 0.35)' : 'rgba(251, 146, 60, 0.42)'));
      ctx.fillRect(px, py, p.size, p.size);
    }
    if (snapshot.weather === 1) {
      ctx.fillStyle = 'rgba(148, 163, 184, 0.14)';
      ctx.fillRect(0, 0, VIEW_W, VIEW_H);
    }

    // Soft cinematic edge vignette so the arena pops like modern indie pixel RPGs
    const vig = ctx.createRadialGradient(VIEW_W * 0.5, VIEW_H * 0.5, VIEW_H * 0.38, VIEW_W * 0.5, VIEW_H * 0.5, VIEW_W * 0.65);
    vig.addColorStop(0, 'rgba(0, 0, 0, 0)');
    vig.addColorStop(1, 'rgba(4, 7, 16, 0.44)');
    ctx.fillStyle = vig;
    ctx.fillRect(0, 0, VIEW_W, VIEW_H);

    // Cinematic Realm Transition Banner when entering a Portal/Staircase
    if (this.transitionBanner) {
      const age = (t * 1000 - this.transitionBanner.born) / 1000;
      if (age > 1.8) {
        this.transitionBanner = null;
      } else {
        const alpha = age < 0.3 ? age / 0.3 : (age > 1.2 ? Math.max(0, 1 - (age - 1.2) / 0.6) : 1);
        const names = [
          'STAGE 1: LEMBAH ES HELHEIM',
          'STAGE 2: DANAU SEMBILAN',
          'STAGE 3: JURANG BIFROST',
          'STAGE 4: PELATARAN VALHALLA',
        ];
        ctx.save();
        ctx.fillStyle = `rgba(6, 10, 20, ${(alpha * 0.72).toFixed(2)})`;
        ctx.fillRect(0, VIEW_H * 0.41, VIEW_W, 74);
        ctx.strokeStyle = `rgba(251, 191, 36, ${(alpha * 0.85).toFixed(2)})`;
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.moveTo(VIEW_W * 0.2, VIEW_H * 0.41); ctx.lineTo(VIEW_W * 0.8, VIEW_H * 0.41);
        ctx.moveTo(VIEW_W * 0.2, VIEW_H * 0.41 + 74); ctx.lineTo(VIEW_W * 0.8, VIEW_H * 0.41 + 74);
        ctx.stroke();
        ctx.font = 'bold 22px sans-serif';
        ctx.textAlign = 'center';
        ctx.fillStyle = `rgba(254, 243, 199, ${alpha.toFixed(2)})`;
        ctx.fillText(names[this.transitionBanner.stage] || 'REALM BARU', VIEW_W * 0.5, VIEW_H * 0.41 + 44);
        ctx.restore();
      }
    }
  }

  drawTopBossBanner(ctx, snapshot) {
    const b = snapshot.active_stage_boss || (snapshot.boss ? {
      name: 'Valkyrie Queen Sigrun',
      hp: snapshot.boss.hp,
      max_hp: snapshot.boss.max_hp,
      shield: snapshot.boss.eigen_shield_active,
    } : null);
    if (!b) return;
    const dist = Math.hypot((snapshot.active_stage_boss?.x ?? snapshot.boss.x) - snapshot.player.x, (snapshot.active_stage_boss?.y ?? snapshot.boss.y) - snapshot.player.y);
    if (dist > 340) return;

    const bw = 420, bx = (VIEW_W - bw) * 0.5, by = 18;
    ctx.fillStyle = 'rgba(9, 13, 24, 0.84)';
    ctx.fillRect(bx - 12, by - 8, bw + 24, 42);
    ctx.strokeStyle = b.shield ? '#fde047' : '#b45309';
    ctx.lineWidth = 2;
    ctx.strokeRect(bx - 12, by - 8, bw + 24, 42);

    ctx.font = 'bold 14px sans-serif';
    ctx.fillStyle = '#fef3c7';
    ctx.fillText(b.shield ? `${b.name} [EIGEN AEGIS]` : b.name, bx, by + 10);

    const pct = Math.max(0, Math.min(1, b.hp / Math.max(1, b.max_hp)));
    ctx.fillStyle = '#1e293b';
    ctx.fillRect(bx, by + 18, bw, 10);
    ctx.fillStyle = b.shield ? '#fde047' : '#dc2626';
    ctx.fillRect(bx, by + 18, bw * pct, 10);
  }

  getFxUniforms(snapshot) {
    return {
      weather: snapshot?.weather ?? 0,
      playerScreen: snapshot?.player
        ? [(snapshot.player.x - this.cameraX) * SCALE, (snapshot.player.y - this.cameraY) * SCALE]
        : [VIEW_W * 0.5, VIEW_H * 0.5],
      prismCenter: snapshot?.prism_field ? [(snapshot.prism_field.x - this.cameraX) * SCALE, (snapshot.prism_field.y - this.cameraY) * SCALE] : null,
      prismRadius: (snapshot?.prism_field?.radius ?? 0) * SCALE,
      shockwaveCenter: snapshot?.fx?.shockwave_origin
        ? [(snapshot.fx.shockwave_origin[0] - this.cameraX) * SCALE, (snapshot.fx.shockwave_origin[1] - this.cameraY) * SCALE]
        : null,
      shockwaveProgress: snapshot?.fx?.shockwave_progress ?? 0,
    };
  }
}
