import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";

const SIZE = 64;

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c ^= buf[i];
    for (let k = 0; k < 8; k++) {
      c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
    }
  }
  return (c ^ 0xffffffff) >>> 0;
}

function pngChunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length, 0);
  const typeBuf = Buffer.from(type, "ascii");
  const crcInput = Buffer.concat([typeBuf, data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(crcInput), 0);
  return Buffer.concat([len, typeBuf, data, crc]);
}

function encodeRgbaPng(width, height, rgba) {
  const stride = width * 4;
  const raw = Buffer.alloc((stride + 1) * height);
  for (let y = 0; y < height; y++) {
    raw[y * (stride + 1)] = 0;
    rgba.copy(raw, y * (stride + 1) + 1, y * stride, (y + 1) * stride);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8;
  ihdr[9] = 6; // RGBA
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;

  const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  const idat = zlib.deflateSync(raw, { level: 9 });
  return Buffer.concat([
    sig,
    pngChunk("IHDR", ihdr),
    pngChunk("IDAT", idat),
    pngChunk("IEND", Buffer.alloc(0)),
  ]);
}

function smoothstep(edge0, edge1, x) {
  const t = Math.max(0, Math.min(1, (x - edge0) / (edge1 - edge0)));
  return t * t * (3 - 2 * t);
}

function distSegment(px, py, ax, ay, bx, by) {
  const vx = bx - ax;
  const vy = by - ay;
  const wx = px - ax;
  const wy = py - ay;
  const c1 = wx * vx + wy * vy;
  if (c1 <= 0) return Math.hypot(px - ax, py - ay);
  const c2 = vx * vx + vy * vy;
  if (c2 <= c1) return Math.hypot(px - bx, py - by);
  const b = c1 / c2;
  const pbx = ax + b * vx;
  const pby = ay + b * vy;
  return Math.hypot(px - pbx, py - pby);
}

function rasterizeWhiteAlpha(sdfFn) {
  const out = Buffer.alloc(SIZE * SIZE * 4);
  const samples = 4; // 4x4 supersampling for smooth edges
  for (let y = 0; y < SIZE; y++) {
    for (let x = 0; x < SIZE; x++) {
      let sum = 0;
      for (let sy = 0; sy < samples; sy++) {
        for (let sx = 0; sx < samples; sx++) {
          const px = x + (sx + 0.5) / samples;
          const py = y + (sy + 0.5) / samples;
          sum += sdfFn(px, py);
        }
      }
      const cov = Math.max(0, Math.min(1, sum / (samples * samples)));
      const idx = (y * SIZE + x) * 4;
      out[idx] = 255;
      out[idx + 1] = 255;
      out[idx + 2] = 255;
      out[idx + 3] = Math.round(cov * 255);
    }
  }
  return out;
}

// OpenRouter: rounded ring node splitting into dual routed branches + arrowheads
function openrouterAlpha(x, y) {
  const dSeg1 = distSegment(x, y, 13, 32, 29, 32) - 3.6;
  const dSeg2 = distSegment(x, y, 29, 32, 47, 18) - 3.4;
  const dSeg3 = distSegment(x, y, 29, 32, 47, 46) - 3.4;
  const dTopHead1 = distSegment(x, y, 39, 16, 49, 17.5) - 2.6;
  const dTopHead2 = distSegment(x, y, 45.5, 27, 49, 17.5) - 2.6;
  const dBotHead1 = distSegment(x, y, 39, 48, 49, 46.5) - 2.6;
  const dBotHead2 = distSegment(x, y, 45.5, 37, 49, 46.5) - 2.6;
  const dHub = Math.hypot(x - 14, y - 32) - 6.2;
  const d = Math.min(
    dSeg1,
    dSeg2,
    dSeg3,
    dTopHead1,
    dTopHead2,
    dBotHead1,
    dBotHead2,
    dHub
  );
  return 1 - smoothstep(-0.7, 0.7, d);
}

// Gemini CLI: crisp 4-point Gemini star paired with a terminal > prompt badge
function geminiCliAlpha(x, y) {
  // Four-point curved diamond star centered at (26, 28)
  const sx = Math.abs(x - 25.5) / 15.5;
  const sy = Math.abs(y - 28.0) / 15.5;
  const starDist = (Math.pow(sx, 0.62) + Math.pow(sy, 0.62) - 1.0) * 14.0;
  // Terminal prompt chevron `>_` at bottom-right
  const dChev1 = distSegment(x, y, 37, 39, 45, 45) - 2.7;
  const dChev2 = distSegment(x, y, 45, 45, 37, 51) - 2.7;
  const dUnderscore = distSegment(x, y, 47, 51, 55, 51) - 2.4;
  const d = Math.min(starDist, dChev1, dChev2, dUnderscore);
  return 1 - smoothstep(-0.7, 0.7, d);
}

const __filename = fileURLToPath(import.meta.url);
const root = path.resolve(path.dirname(__filename), "..");
const logosDir = path.join(root, "assets", "logos");
const svgDir = path.join(logosDir, "svg");
fs.mkdirSync(svgDir, { recursive: true });

const openrouterSvg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <circle cx="14" cy="32" r="6.2" fill="#FFFFFF"/>
  <path d="M14 32H29L48 18M29 32L48 46" stroke="#FFFFFF" stroke-width="6.5" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M39 16L49 17.5L45.5 27M39 48L49 46.5L45.5 37" stroke="#FFFFFF" stroke-width="5.2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
`;

const geminiCliSvg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <path d="M25.5 11C27.4 21.8 31.7 26.1 42.5 28C31.7 29.9 27.4 34.2 25.5 45C23.6 34.2 19.3 29.9 8.5 28C19.3 26.1 23.6 21.8 25.5 11Z" fill="#FFFFFF"/>
  <path d="M37 39L45 45L37 51M47 51H55" stroke="#FFFFFF" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
`;

fs.writeFileSync(path.join(svgDir, "openrouter.svg"), openrouterSvg, "utf8");
fs.writeFileSync(path.join(svgDir, "gemini_cli.svg"), geminiCliSvg, "utf8");
fs.writeFileSync(path.join(logosDir, "openrouter.png"), encodeRgbaPng(SIZE, SIZE, rasterizeWhiteAlpha(openrouterAlpha)));
fs.writeFileSync(path.join(logosDir, "gemini_cli.png"), encodeRgbaPng(SIZE, SIZE, rasterizeWhiteAlpha(geminiCliAlpha)));

const expectedLogos = [
  "antigravity.png",
  "nine_router.png",
  "claude_code.png",
  "codex.png",
  "cursor.png",
  "github_copilot.png",
  "kiro.png",
  "zai.png",
  "grok.png",
  "devin.png",
  "command_code.png",
  "token_harbor.png",
  "local_activity.png",
  "openrouter.png",
  "gemini_cli.png",
];

for (const name of expectedLogos) {
  const p = path.join(logosDir, name);
  const b = fs.readFileSync(p);
  const w = b.readUInt32BE(16);
  const h = b.readUInt32BE(20);
  if (w !== 64 || h !== 64 || b[25] !== 6) {
    throw new Error(`Invalid logo PNG ${name}: ${w}x${h} type=${b[25]}`);
  }
}
console.log(`Verified ${expectedLogos.length} 64x64 RGBA provider logos in ${logosDir}`);
