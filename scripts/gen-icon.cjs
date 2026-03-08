/**
 * Generate minimal icon.ico for Tauri Windows build.
 * Run from project root: node scripts/gen-icon.cjs
 */
const fs = require('fs');
const path = require('path');

const outDir = path.join(__dirname, '..', 'src-tauri', 'icons');
const outFile = path.join(outDir, 'icon.ico');

// ICO: header (6) + directory entry (16) = 22, then BMP data
// 32x32 32bpp BMP in ICO: BITMAPINFOHEADER 40 + XOR 32*32*4 + AND 32*4 = 4264
const bmpSize = 40 + 32 * 32 * 4 + Math.ceil((32 * 32) / 8);
const offset = 22;

const header = Buffer.alloc(6);
header.writeUInt16LE(0, 0);   // reserved
header.writeUInt16LE(1, 2);   // type 1 = icon
header.writeUInt16LE(1, 4);   // count

const entry = Buffer.alloc(16);
entry[0] = 32;   // width
entry[1] = 32;   // height
entry[2] = 0;    // colors
entry[3] = 0;    // reserved
entry.writeUInt16LE(1, 4);    // planes
entry.writeUInt16LE(32, 6);   // bpp
entry.writeUInt32LE(bmpSize, 8);
entry.writeUInt32LE(offset, 12);

// BITMAPINFOHEADER (40 bytes): height doubled for ICO (XOR+AND)
const bih = Buffer.alloc(40);
bih.writeUInt32LE(40, 0);      // size
bih.writeInt32LE(32, 4);       // width
bih.writeInt32LE(64, 8);       // height (32*2)
bih.writeUInt16LE(1, 12);      // planes
bih.writeUInt16LE(32, 14);     // bit count
bih.writeUInt32LE(0, 16);      // compression

// Pixels: 32*32*4 BGRA, bottom-up. Simple blue (#2563eb) fill
const b = 0xeb, g = 0x63, r = 0x25, a = 255;
const xor = Buffer.alloc(32 * 32 * 4);
for (let i = 0; i < 32 * 32; i++) {
  xor[i * 4 + 0] = b;
  xor[i * 4 + 1] = g;
  xor[i * 4 + 2] = r;
  xor[i * 4 + 3] = a;
}

// AND mask: 32 rows, 4 bytes per row (32 bits), all 0 = no transparency in mask
const andSize = Math.ceil((32 * 32) / 8);
const and = Buffer.alloc(andSize, 0);

fs.mkdirSync(outDir, { recursive: true });
const bmp = Buffer.concat([bih, xor, and]);
const ico = Buffer.concat([header, entry, bmp]);
fs.writeFileSync(outFile, ico);
console.log('Written:', outFile);
