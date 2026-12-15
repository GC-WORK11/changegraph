// Changegraph signature texture: pale blue grain wash + ASCII character print.
// One blue ink #3899D8 at varying coverage. Glyphs in order of increasing ink:
// space, period, colon, plus, asterisk, equals, hash. Rendered once to canvas —
// static, decorative, non-selectable, out of screen-reader and keyboard order.

// deterministic value noise — stable across resizes for the same cell
function hash(x: number, y: number): number {
  let h = (x * 374761393 + y * 668265263) | 0;
  h = (h ^ (h >> 13)) | 0;
  h = Math.imul(h, 1274126177) | 0;
  return ((h ^ (h >> 16)) >>> 0) / 4294967295;
}

function smoothNoise(x: number, y: number): number {
  const xi = Math.floor(x), yi = Math.floor(y);
  const xf = x - xi, yf = y - yi;
  const u = xf * xf * (3 - 2 * xf), v = yf * yf * (3 - 2 * yf);
  const a = hash(xi, yi), b = hash(xi + 1, yi), c = hash(xi, yi + 1), d = hash(xi + 1, yi + 1);
  return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
}

function fbm(x: number, y: number): number {
  return (
    smoothNoise(x * 0.011, y * 0.011) * 0.55 +
    smoothNoise(x * 0.031, y * 0.031) * 0.3 +
    smoothNoise(x * 0.083, y * 0.083) * 0.15
  );
}

const RAMP = [' ', '.', ':', '+', '*', '=', '#'];

export interface TextureOptions {
  organic?: boolean;
  rightHeavy?: boolean;
  // vertical center of the band as a fraction of canvas height, and its thickness
  bandCenter: number;
  bandWidth: number;
  // horizontal soft edges
  edgeSoftness: number;
  // rectangle to feather behind (the composer), in canvas px — reduced ink, not zero
  feather?: { x: number; y: number; w: number; h: number };
  cell?: number;
  fontPx?: number;
  alphaScale?: number;
}

export function paintTexture(canvas: HTMLCanvasElement, opts: TextureOptions): void {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const w = canvas.width, h = canvas.height;
  const cell = opts.cell ?? 9;
  const fontPx = opts.fontPx ?? 10;
  const alphaScale = opts.alphaScale ?? 1;
  ctx.clearRect(0, 0, w, h);

  // 1) pale blue grain wash underneath — a soft horizontal band with noisy alpha
  const wash = ctx.createLinearGradient(0, 0, 0, h);
  const c = opts.bandCenter, bw = opts.bandWidth;
  wash.addColorStop(Math.max(0, c - bw * 1.6), 'rgba(180, 216, 240, 0)');
  wash.addColorStop(Math.max(0, c - bw * 0.5), 'rgba(178, 214, 242, 0.34)');
  wash.addColorStop(c, 'rgba(168, 208, 240, 0.46)');
  wash.addColorStop(Math.min(1, c + bw * 0.5), 'rgba(178, 214, 242, 0.34)');
  wash.addColorStop(Math.min(1, c + bw * 1.6), 'rgba(180, 216, 240, 0)');
  ctx.fillStyle = wash;
  ctx.fillRect(0, 0, w, h);

  // fine grain speckle over the wash
  const img = ctx.getImageData(0, 0, w, h);
  const data = img.data;
  for (let i = 0; i < data.length; i += 16) {
    const n = (hash(i % w, (i / w) | 0) - 0.5) * 14;
    data[i] = Math.max(0, Math.min(255, data[i] + n));
    data[i + 1] = Math.max(0, Math.min(255, data[i + 1] + n));
    data[i + 2] = Math.max(0, Math.min(255, data[i + 2] + n));
  }
  ctx.putImageData(img, 0, 0);

  // 2) ASCII character print
  ctx.font = `${fontPx}px "IBM Plex Mono", monospace`;
  ctx.textBaseline = 'top';
  const cols = Math.ceil(w / cell), rows = Math.ceil(h / cell);
  for (let gy = 0; gy < rows; gy++) {
    for (let gx = 0; gx < cols; gx++) {
      const px = gx * cell, py = gy * cell;
      const nx = px / w, ny = py / h;
      // vertical band profile — gaussian around bandCenter
      const dv = (ny - c) / bw;
      const vband = Math.exp(-dv * dv * 2.1);
      // horizontal — mostly full width, soft irregular edges
      const edge = opts.edgeSoftness;
      const hx = Math.min(nx / edge, (1 - nx) / edge, 1);
      const hband = Math.max(0, Math.min(1, hx + (fbm(px, py) - 0.5) * 0.7));
      // noise shapes the interior unevenly
      const n = fbm(px + 400, py + 120);
      let d: number;
      if ((arguments.length, true) && vband > 0) {
        // organic mode: glyph presence is noise-gated, denser toward the right
        const rh = 0.35 + 0.85 * nx;
        const gate = fbm(px + 90, py + 700);
        d = Math.pow(vband * hband, 0.6) * rh * (0.35 + 0.95 * n) * (gate > 0.48 ? 1 : gate > 0.38 ? 0.5 : 0.15);
      } else {
        d = Math.pow(vband * hband, 0.6) * (0.52 + 0.85 * n);
      }
      // feather behind the composer zone
      if (opts.feather) {
        const f = opts.feather;
        if (px > f.x - 30 && px < f.x + f.w + 30 && py > f.y - 24 && py < f.y + f.h + 24) {
          d *= 0.45;
        }
      }
      d = Math.max(0, Math.min(1, d));
      if (d < 0.04) continue;
      const idx = Math.min(RAMP.length - 1, Math.floor(d * RAMP.length));
      const glyph = RAMP[idx];
      if (glyph === ' ') continue;
      const alpha = Math.min(1, (0.28 + 0.68 * d)) * alphaScale;
      ctx.fillStyle = `rgba(56, 153, 216, ${alpha.toFixed(3)})`;
      ctx.fillText(glyph, px, py);
    }
  }
}
