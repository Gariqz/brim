import { copyFileSync, existsSync, mkdirSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const webDir = path.resolve(scriptDir, '..');
const repoRoot = path.resolve(webDir, '..');

const sourceBrandDir = path.join(repoRoot, 'assets', 'brand');
const sourceLogosDir = path.join(repoRoot, 'assets', 'logos');
const sourceProofsDir = path.join(repoRoot, '.github', 'readme');

const publicAssetsDir = path.join(webDir, 'public', 'assets');
const destBrandDir = path.join(publicAssetsDir, 'brand');
const destLogosDir = path.join(publicAssetsDir, 'logos');
const destProofsDir = path.join(publicAssetsDir, 'proofs');

const hasParentSources =
  existsSync(sourceBrandDir) || existsSync(sourceLogosDir) || existsSync(sourceProofsDir);

if (!hasParentSources) {
  console.log('sync-assets: parent asset sources absent, keeping committed public/assets.');
  process.exit(0);
}

let copiedCount = 0;

function copyIfPresent(src, dest) {
  if (!existsSync(src)) {
    return;
  }
  mkdirSync(path.dirname(dest), { recursive: true });
  copyFileSync(src, dest);
  copiedCount += 1;
}

function copyPngDirectory(srcDir, destDir) {
  if (!existsSync(srcDir)) {
    return;
  }
  mkdirSync(destDir, { recursive: true });
  const entries = readdirSync(srcDir, { withFileTypes: true });
  for (const entry of entries) {
    if (entry.isFile() && entry.name.toLowerCase().endsWith('.png')) {
      copyFileSync(path.join(srcDir, entry.name), path.join(destDir, entry.name));
      copiedCount += 1;
    }
  }
}

copyIfPresent(path.join(sourceBrandDir, 'brim-mark.svg'), path.join(destBrandDir, 'brim-mark.svg'));
copyIfPresent(path.join(sourceBrandDir, 'brim-app-icon.svg'), path.join(destBrandDir, 'brim-app-icon.svg'));
copyIfPresent(path.join(sourceBrandDir, 'brim-icon-128.png'), path.join(destBrandDir, 'brim-icon-128.png'));

copyPngDirectory(sourceLogosDir, destLogosDir);
copyPngDirectory(sourceProofsDir, destProofsDir);

console.log(`sync-assets: synced ${copiedCount} asset files into public/assets.`);
