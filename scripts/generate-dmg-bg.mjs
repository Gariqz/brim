import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const DEFAULT_OUT = path.resolve(__dirname, '../assets/brand/dmg-background.png');

// Retina 2x canvas for a 660x420 Finder window
const WIDTH = 1320;
const HEIGHT = 840;
const SCALE = 2;
// 144 DPI = 5669 pixels per meter so macOS Finder maps 1320x840 px -> 660x420 pt
const PPM_144_DPI = 5669;

function parseArgs(argv) {
  let outPath = DEFAULT_OUT;
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === '--out' && argv[i + 1]) {
      outPath = path.resolve(argv[i + 1]);
      i += 1;
    } else if (argv[i] === '-h' || argv[i] === '--help') {
      console.log('Usage: node scripts/generate-dmg-bg.mjs [--out <path>]');
      process.exit(0);
    } else {
      console.error(`Unknown argument: ${argv[i]}`);
      process.exit(1);
    }
  }
  return outPath;
}

const clamp = (v, lo, hi) => (v < lo ? lo : v > hi ? hi : v);
const lerp = (a, b, t) => a + (b - a) * t;
const smoothstep = (edge0, edge1, x) => {
  const t = clamp((x - edge0) / (edge1 - edge0), 0, 1);
  return t * t * (3 - 2 * t);
};

// Analytical SDF primitives in 2x pixel space
function sdRoundedRect(px, py, cx, cy, halfW, halfH, r) {
  const dx = Math.abs(px - cx) - (halfW - r);
  const dy = Math.abs(py - cy) - (halfH - r);
  const qx = Math.max(dx, 0);
  const qy = Math.max(dy, 0);
  return Math.hypot(qx, qy) + Math.min(Math.max(dx, dy), 0) - r;
}

function sdSegment(px, py, ax, ay, bx, by) {
  const pax = px - ax;
  const pay = py - ay;
  const bax = bx - ax;
  const bay = by - ay;
  const lenSq = bax * bax + bay * bay;
  const h = lenSq > 0 ? clamp((pax * bax + pay * bay) / lenSq, 0, 1) : 0;
  return Math.hypot(pax - bax * h, pay - bay * h);
}

function sdPolyline(px, py, points) {
  let minD = Infinity;
  for (let i = 0; i < points.length - 1; i += 1) {
    const d = sdSegment(
      px,
      py,
      points[i][0],
      points[i][1],
      points[i + 1][0],
      points[i + 1][1],
    );
    if (d < minD) minD = d;
  }
  return minD;
}

function sampleCubicBezier(p0, p1, p2, p3, segments) {
  const pts = [];
  for (let i = 0; i <= segments; i += 1) {
    const t = i / segments;
    const u = 1 - t;
    const tt = t * t;
    const uu = u * u;
    const uuu = uu * u;
    const ttt = tt * t;
    pts.push([
      uuu * p0[0] + 3 * uu * t * p1[0] + 3 * u * tt * p2[0] + ttt * p3[0],
      uuu * p0[1] + 3 * uu * t * p1[1] + 3 * u * tt * p2[1] + ttt * p3[1],
    ]);
  }
  return pts;
}

// Porter-Duff source-over composite in 0..255 sRGB float space
function blendOver(buf, idx, r, g, b, a) {
  if (a <= 0.0005) return;
  const alpha = clamp(a, 0, 1);
  const inv = 1 - alpha;
  buf[idx] = buf[idx] * inv + r * alpha;
  buf[idx + 1] = buf[idx + 1] * inv + g * alpha;
  buf[idx + 2] = buf[idx + 2] * inv + b * alpha;
}

function drawLiquidGlassSocket(buf, cx1x, wellCenterY1x, accentRGB) {
  const cx = cx1x * SCALE;
  const cyWell = wellCenterY1x * SCALE;

  // Exact concentric macOS Tahoe geometry: 16 pt equal side/top wall + extra bottom tray for Finder label
  const padWall = 16 * SCALE;
  const wellHalf = (120 / 2) * SCALE; // 120 pt -> 240 px icon well centered at y = 195 @1x
  const wellRadius = 20 * SCALE;

  const halfW = wellHalf + padWall; // 152 pt wide -> 304 px
  const outerTop = cyWell - wellHalf - padWall; // 119 pt
  const outerBot = cyWell + wellHalf + 41 * SCALE; // 296 pt (clean room for Finder label below y=256)
  const cyOuter = (outerTop + outerBot) / 2;
  const halfH = (outerBot - outerTop) / 2;
  const radius = wellRadius + padWall; // 36 pt concentric outer radius

  const pad = 28;
  const x0 = Math.max(0, Math.floor(cx - halfW - pad));
  const x1 = Math.min(WIDTH - 1, Math.ceil(cx + halfW + pad));
  const y0 = Math.max(0, Math.floor(cyOuter - halfH - pad));
  const y1 = Math.min(HEIGHT - 1, Math.ceil(cyOuter + halfH + pad));

  for (let y = y0; y <= y1; y += 1) {
    const ny = clamp((y - outerTop) / (2 * halfH), 0, 1);
    for (let x = x0; x <= x1; x += 1) {
      const idx = (y * WIDTH + x) * 3;
      const dOuter = sdRoundedRect(x, y, cx, cyOuter, halfW, halfH, radius);

      // Soft ambient drop shadow just outside outer socket
      if (dOuter > 0 && dOuter < 26) {
        const shadowA = 0.28 * Math.exp(-dOuter * 0.16);
        blendOver(buf, idx, 3, 5, 9, shadowA);
      }

      // Smoked translucent glass fill inside outer socket
      const fillCov = smoothstep(0.75, -0.75, dOuter);
      if (fillCov > 0) {
        const glassAlpha = lerp(0.054, 0.018, ny) * fillCov;
        blendOver(buf, idx, 255, 255, 255, glassAlpha);

        // Subtle radial spotlight centered behind the 96x96 app icon target
        const distGlow = Math.hypot((x - cx) / 140, (y - cyWell) / 132);
        const glow = Math.max(0, 1 - distGlow);
        const glowA = glow * glow * 0.068 * fillCov;
        blendOver(buf, idx, accentRGB[0], accentRGB[1], accentRGB[2], glowA);
      }

      // Inner concentric squircle drop well (y = 195 @1x) cleanly above the Finder filename label
      const dWell = sdRoundedRect(x, y, cx, cyWell, wellHalf, wellHalf, wellRadius);
      const wellFillCov = smoothstep(0.75, -0.75, dWell);
      if (wellFillCov > 0) {
        blendOver(buf, idx, 5, 8, 14, 0.34 * wellFillCov);
      }
      const wellRingCov =
        smoothstep(1.2, 0.0, Math.abs(dWell + 0.5)) *
        lerp(0.085, 0.032, clamp((y - (cyWell - wellHalf)) / (2 * wellHalf), 0, 1));
      if (wellRingCov > 0) {
        blendOver(buf, idx, 255, 255, 255, wellRingCov);
      }

      // Outer card directional specular bevel rim (top bright -> mid subtle -> bottom soft)
      const rimCov = smoothstep(1.35, 0.0, Math.abs(dOuter));
      if (rimCov > 0) {
        const rimAlpha =
          ny < 0.45
            ? lerp(0.22, 0.058, ny / 0.45)
            : lerp(0.058, 0.105, (ny - 0.45) / 0.55);
        blendOver(buf, idx, 255, 255, 255, rimAlpha * rimCov);
      }
    }
  }
}

function drawBrimMark(buf, centerX1x, centerY1x, size1x) {
  // Matches assets/brand/brim-mark.svg geometry in a 64x64 viewBox
  const s = (size1x * SCALE) / 64;
  const ox = centerX1x * SCALE - 32 * s;
  const oy = centerY1x * SCALE - 32 * s;
  const tx = (vx) => ox + vx * s;
  const ty = (vy) => oy + vy * s;

  const arcPts = sampleCubicBezier(
    [tx(11), ty(20)],
    [tx(18), ty(12.5)],
    [tx(46), ty(12.5)],
    [tx(53), ty(20)],
    96,
  );
  const arcHalfStroke = (5.5 * s) / 2;

  const pills = [
    { x: 14, y: 29, w: 8.5, h: 24, r: 4.25, kind: 'left' },
    { x: 27.75, y: 21, w: 8.5, h: 32, r: 4.25, kind: 'center' },
    { x: 41.5, y: 36, w: 8.5, h: 17, r: 4.25, kind: 'right' },
  ].map((p) => ({
    cx: tx(p.x + p.w / 2),
    cy: ty(p.y + p.h / 2),
    hw: (p.w / 2) * s,
    hh: (p.h / 2) * s,
    r: p.r * s,
    top: ty(p.y),
    bot: ty(p.y + p.h),
    kind: p.kind,
  }));

  const x0 = Math.max(0, Math.floor(ox - 16));
  const x1 = Math.min(WIDTH - 1, Math.ceil(ox + 64 * s + 16));
  const y0 = Math.max(0, Math.floor(oy - 16));
  const y1 = Math.min(HEIGHT - 1, Math.ceil(oy + 64 * s + 16));

  for (let y = y0; y <= y1; y += 1) {
    for (let x = x0; x <= x1; x += 1) {
      const idx = (y * WIDTH + x) * 3;

      // Soft meniscus teal halo behind the mark
      const dHalo = Math.hypot((x - centerX1x * SCALE) / 76, (y - centerY1x * SCALE) / 56);
      if (dHalo < 1) {
        const halo = (1 - dHalo) * (1 - dHalo);
        blendOver(buf, idx, 42, 196, 214, halo * 0.08);
      }

      // Curved meniscus arc
      const dArc = sdPolyline(x, y, arcPts) - arcHalfStroke;
      const arcCov = smoothstep(0.85, -0.85, dArc);
      if (arcCov > 0) {
        const horiz = clamp(Math.abs(x - centerX1x * SCALE) / (21 * s), 0, 1);
        const ar = lerp(110, 214, horiz);
        const ag = lerp(239, 238, horiz);
        const ab = lerp(255, 245, horiz);
        const aa = lerp(0.96, 0.72, horiz) * arcCov;
        blendOver(buf, idx, ar, ag, ab, aa);
      }

      // Three stepped gauge pills
      for (const pill of pills) {
        const dPill = sdRoundedRect(x, y, pill.cx, pill.cy, pill.hw, pill.hh, pill.r);
        const cov = smoothstep(0.85, -0.85, dPill);
        if (cov > 0) {
          if (pill.kind === 'center') {
            const t = clamp((y - pill.top) / (pill.bot - pill.top), 0, 1);
            blendOver(
              buf,
              idx,
              lerp(96, 22, t),
              lerp(239, 174, t),
              lerp(255, 198, t),
              0.96 * cov,
            );
          } else if (pill.kind === 'left') {
            blendOver(buf, idx, 245, 245, 247, 0.84 * cov);
          } else {
            blendOver(buf, idx, 245, 245, 247, 0.48 * cov);
          }
        }
      }
    }
  }
}

function drawChevronArrow(buf, startX1x, endX1x, centerY1x) {
  // Clean architectural shaft + rounded chevron head between sockets
  const xStart = startX1x * SCALE;
  const xEnd = endX1x * SCALE;
  const cy = centerY1x * SCALE;
  const tipX = xEnd - 4 * SCALE;
  const wingX = tipX - 13 * SCALE;
  const wingHalfY = 11.5 * SCALE;
  const shaftEnd = tipX - 1.5 * SCALE;
  const strokeHalf = 1.25 * SCALE;

  const chevronTop = [
    [wingX, cy - wingHalfY],
    [tipX, cy],
  ];
  const chevronBot = [
    [wingX, cy + wingHalfY],
    [tipX, cy],
  ];

  const x0 = Math.max(0, Math.floor(xStart - 24));
  const x1 = Math.min(WIDTH - 1, Math.ceil(xEnd + 24));
  const y0 = Math.max(0, Math.floor(cy - wingHalfY - 24));
  const y1 = Math.min(HEIGHT - 1, Math.ceil(cy + wingHalfY + 24));

  for (let y = y0; y <= y1; y += 1) {
    for (let x = x0; x <= x1; x += 1) {
      const idx = (y * WIDTH + x) * 3;

      // Subtle localized teal aura near arrow tip
      const dAura = Math.hypot((x - (tipX - 8)) / 54, (y - cy) / 34);
      if (dAura < 1) {
        blendOver(buf, idx, 42, 196, 214, (1 - dAura) * (1 - dAura) * 0.055);
      }

      const dShaft = sdSegment(x, y, xStart, cy, shaftEnd, cy) - strokeHalf;
      const dHead = Math.min(
        sdSegment(x, y, chevronTop[0][0], chevronTop[0][1], chevronTop[1][0], chevronTop[1][1]),
        sdSegment(x, y, chevronBot[0][0], chevronBot[0][1], chevronBot[1][0], chevronBot[1][1]),
      ) - strokeHalf;

      const d = Math.min(dShaft, dHead);
      const cov = smoothstep(0.85, -0.85, d);
      if (cov > 0) {
        const t = clamp((x - xStart) / (tipX - xStart), 0, 1);
        // Muted cool silver fading in -> luminous Apple Teal at chevron head
        const r = lerp(132, 74, Math.pow(t, 1.35));
        const g = lerp(142, 224, Math.pow(t, 1.1));
        const b = lerp(158, 242, Math.pow(t, 0.9));
        const alpha = lerp(0.18, 0.94, Math.pow(t, 0.72)) * cov;
        blendOver(buf, idx, r, g, b, alpha);
      }
    }
  }
}

function renderBackground() {
  const buf = new Float32Array(WIDTH * HEIGHT * 3);

  // Outer frame perimeter coordinates (inset 14 pt on 660x420)
  const frameCX = WIDTH / 2;
  const frameCY = HEIGHT / 2;
  const frameHW = (WIDTH / 2) - 14 * SCALE;
  const frameHH = (HEIGHT / 2) - 14 * SCALE;
  const frameR = 18 * SCALE;

  // Large subtle horizon meniscus arc echoing Brim's mark below the header badge
  const arcCenterX = WIDTH / 2;
  const arcCenterY = 556 * SCALE;
  const arcRadius = 468 * SCALE;

  for (let y = 0; y < HEIGHT; y += 1) {
    const ny = y / (HEIGHT - 1);
    // Deep nocturnal ink ramp (#0E131D -> #0A0D14 -> #07090E)
    const baseR = ny < 0.5 ? lerp(14, 10, ny * 2) : lerp(10, 7, (ny - 0.5) * 2);
    const baseG = ny < 0.5 ? lerp(19, 13, ny * 2) : lerp(13, 9, (ny - 0.5) * 2);
    const baseB = ny < 0.5 ? lerp(29, 20, ny * 2) : lerp(20, 14, (ny - 0.5) * 2);

    for (let x = 0; x < WIDTH; x += 1) {
      const idx = (y * WIDTH + x) * 3;
      buf[idx] = baseR;
      buf[idx + 1] = baseG;
      buf[idx + 2] = baseB;

      // Subtle top-center radial Apple Teal / Blue Liquid Glass aura
      const dxTeal = (x - WIDTH * 0.5) / (360 * SCALE);
      const dyTeal = (y - (-12 * SCALE)) / (220 * SCALE);
      const dTeal = Math.hypot(dxTeal, dyTeal);
      if (dTeal < 1) {
        const g = Math.pow(1 - dTeal, 2.1);
        blendOver(buf, idx, 42, 196, 214, g * 0.11);
      }

      const dxBlue = (x - WIDTH * 0.5) / (490 * SCALE);
      const dyBlue = (y - 36 * SCALE) / (280 * SCALE);
      const dBlue = Math.hypot(dxBlue, dyBlue);
      if (dBlue < 1) {
        const g = Math.pow(1 - dBlue, 2.3);
        blendOver(buf, idx, 10, 132, 255, g * 0.045);
      }

      // Hairline horizon meniscus curve across upper field
      if (y < 240 * SCALE) {
        const dArc = Math.abs(Math.hypot(x - arcCenterX, y - arcCenterY) - arcRadius);
        const arcCov = smoothstep(1.2, 0.0, dArc);
        if (arcCov > 0) {
          const edgeFade = smoothstep(320 * SCALE, 80 * SCALE, Math.abs(x - arcCenterX));
          blendOver(buf, idx, 110, 235, 250, 0.065 * arcCov * edgeFade);
        }
      }

      // Subtle interior lift + 1px directional Liquid Glass outer frame hairline
      const dFrame = sdRoundedRect(x, y, frameCX, frameCY, frameHW, frameHH, frameR);
      if (dFrame < 0) {
        const innerLift = lerp(0.014, 0.0, ny);
        if (innerLift > 0) {
          blendOver(buf, idx, 255, 255, 255, innerLift);
        }
      }
      const frameRim = smoothstep(1.25, 0.0, Math.abs(dFrame));
      if (frameRim > 0) {
        const rimA =
          ny < 0.4 ? lerp(0.115, 0.032, ny / 0.4) : lerp(0.032, 0.06, (ny - 0.4) / 0.6);
        blendOver(buf, idx, 255, 255, 255, rimA * frameRim);
      }
    }
  }

  // Left socket (Brim.app) at x=178, icon well centered at y=195 @1x
  drawLiquidGlassSocket(buf, 178, 195, [42, 196, 214]);
  // Right socket (Applications) at x=482, icon well centered at y=195 @1x
  drawLiquidGlassSocket(buf, 482, 195, [155, 181, 224]);

  // Top center signature Brim meniscus mark
  drawBrimMark(buf, 330, 56, 40);

  // Clean vector chevron arrow bridging left -> right drop sockets (x = 278 -> 382 @1x)
  drawChevronArrow(buf, 278, 382, 195);

  return buf;
}

// Deterministic 2D hash dither (-0.5..+0.5 LSB) to prevent 8-bit gradient banding
function ditherOffset(x, y) {
  let h = (x * 374761393 + y * 668265263) ^ 0x5bf03635;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  h ^= h >>> 16;
  return (h & 0xff) / 255 - 0.5;
}

// IEEE 802.3 CRC-32 table
const CRC_TABLE = new Uint32Array(256);
for (let n = 0; n < 256; n += 1) {
  let c = n;
  for (let k = 0; k < 8; k += 1) {
    c = (c & 1) !== 0 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  }
  CRC_TABLE[n] = c >>> 0;
}

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i += 1) {
    c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function makeChunk(type, data) {
  const len = data.length;
  const chunk = Buffer.alloc(12 + len);
  chunk.writeUInt32BE(len, 0);
  chunk.write(type, 4, 4, 'ascii');
  if (len > 0) data.copy(chunk, 8);
  const crc = crc32(chunk.subarray(4, 8 + len));
  chunk.writeUInt32BE(crc, 8 + len);
  return chunk;
}

function encodePngRgb(floatBuf) {
  const rowBytes = 1 + WIDTH * 3;
  const raw = Buffer.alloc(HEIGHT * rowBytes);
  const rowQuant = new Uint8Array(WIDTH * 3);

  for (let y = 0; y < HEIGHT; y += 1) {
    const outRow = y * rowBytes;
    raw[outRow] = 1; // PNG Sub filter for compact compression on smooth gradients
    for (let x = 0; x < WIDTH; x += 1) {
      const sIdx = (y * WIDTH + x) * 3;
      const d = ditherOffset(x, y);
      const qIdx = x * 3;
      const r = clamp(Math.round(floatBuf[sIdx] + d), 0, 255);
      const g = clamp(Math.round(floatBuf[sIdx + 1] + d), 0, 255);
      const b = clamp(Math.round(floatBuf[sIdx + 2] + d), 0, 255);
      rowQuant[qIdx] = r;
      rowQuant[qIdx + 1] = g;
      rowQuant[qIdx + 2] = b;

      const prevR = x > 0 ? rowQuant[qIdx - 3] : 0;
      const prevG = x > 0 ? rowQuant[qIdx - 2] : 0;
      const prevB = x > 0 ? rowQuant[qIdx - 1] : 0;
      raw[outRow + 1 + qIdx] = (r - prevR) & 0xff;
      raw[outRow + 2 + qIdx] = (g - prevG) & 0xff;
      raw[outRow + 3 + qIdx] = (b - prevB) & 0xff;
    }
  }

  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(WIDTH, 0);
  ihdr.writeUInt32BE(HEIGHT, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 2; // color type: RGB
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;

  const phys = Buffer.alloc(9);
  phys.writeUInt32BE(PPM_144_DPI, 0);
  phys.writeUInt32BE(PPM_144_DPI, 4);
  phys[8] = 1; // unit: meters

  const idat = zlib.deflateSync(raw, { level: 9 });
  const signature = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);

  return Buffer.concat([
    signature,
    makeChunk('IHDR', ihdr),
    makeChunk('pHYs', phys),
    makeChunk('IDAT', idat),
    makeChunk('IEND', Buffer.alloc(0)),
  ]);
}

const outPath = parseArgs(process.argv.slice(2));
const floatBuf = renderBackground();
const png = encodePngRgb(floatBuf);

fs.mkdirSync(path.dirname(outPath), { recursive: true });
fs.writeFileSync(outPath, png);
console.log(`Generated ${WIDTH}x${HEIGHT} (144 DPI) PNG -> ${outPath} (${png.length} bytes)`);
