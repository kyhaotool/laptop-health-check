#!/usr/bin/env node
// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
const fs = require('fs');
const path = require('path');
const https = require('https');
const { execSync } = require('child_process');

const REPO = 'kyhaotool/laptop-health-check';
const VERSION =
  process.env.LAPTOP_HEALTH_CHECK_VERSION || `v${require('../package.json').version}`;

function log(msg) { console.log(`[laptop-health-check] ${msg}`); }
function fail(msg) { console.error(`[laptop-health-check] ${msg}`); process.exit(1); }

function assetName() {
  const platform = process.platform;
  const arch = process.arch;
  if (platform === 'win32' && arch === 'x64') return `laptop-health-check-${VERSION.replace(/^v/, '')}-windows-x64.exe`;
  if (platform === 'linux' && arch === 'x64') return `laptop-health-check-${VERSION.replace(/^v/, '')}-linux-x86_64.tar.gz`;
  // fallbacks
  if (platform === 'win32') return `laptop-health-check-${VERSION.replace(/^v/, '')}-windows-x64.exe`;
  if (platform === 'linux') return `laptop-health-check-${VERSION.replace(/^v/, '')}-linux-x86_64.tar.gz`;
  return null;
}

function download(url, dest, redirects = 0) {
  return new Promise((resolve, reject) => {
    if (redirects > 5) return reject(new Error('Too many redirects'));
    const mod = url.startsWith('http:') ? require('http') : https;
    mod.get(url, { headers: { 'User-Agent': 'laptop-health-check-npm-installer' } }, (res) => {
      if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
        res.resume();
        return resolve(download(res.headers.location, dest, redirects + 1));
      }
      if (res.statusCode !== 200) {
        res.resume();
        return reject(new Error(`HTTP ${res.statusCode} for ${url}`));
      }
      const file = fs.createWriteStream(dest);
      res.pipe(file);
      file.on('finish', () => file.close(resolve));
      file.on('error', (e) => { try { fs.unlinkSync(dest); } catch {} reject(e); });
    }).on('error', reject);
  });
}

async function main() {
  const name = assetName();
  if (!name) fail(`Unsupported platform: ${process.platform} ${process.arch}`);

  const binDir = path.join(__dirname, 'vendor');
  fs.mkdirSync(binDir, { recursive: true });

  const isWin = process.platform === 'win32';
  const url = `https://github.com/${REPO}/releases/download/${VERSION}/${name}`;
  const downloadPath = path.join(binDir, name);

  log(`Downloading ${url}`);
  try {
    await download(url, downloadPath);
  } catch (e) {
    log(`Download failed (${e.message}).`);
    log(`You can download manually from: https://github.com/${REPO}/releases/tag/${VERSION}`);
    process.exit(0); // don't fail global install hard
  }

  if (isWin) {
    const exe = path.join(binDir, 'laptop-health-check.exe');
    fs.copyFileSync(downloadPath, exe);
    fs.rmSync(downloadPath, { force: true });
  } else {
    // extract tar.gz
    const extractDir = path.join(binDir, 'extract');
    fs.mkdirSync(extractDir, { recursive: true });
    try {
      execSync(`tar -xzf "${downloadPath}" -C "${extractDir}"`, { stdio: 'inherit' });
    } catch (e) {
      fail(`Failed to extract ${downloadPath}: ${e.message}`);
    }
    // find binary
    const entries = fs.readdirSync(extractDir);
    let found = null;
    for (const e of entries) {
      const p = path.join(extractDir, e, 'laptop-health-check');
      if (fs.existsSync(p)) { found = p; break; }
      const p2 = path.join(extractDir, e);
      if (e === 'laptop-health-check') { found = p2; break; }
    }
    if (!found) {
      // try recursive
      const walk = (d) => {
        for (const e of fs.readdirSync(d, { withFileTypes: true })) {
          const p = path.join(d, e.name);
          if (e.isFile() && e.name === 'laptop-health-check') return p;
          if (e.isDirectory()) { const r = walk(p); if (r) return r; }
        }
        return null;
      };
      found = walk(extractDir);
    }
    if (!found) fail('Binary not found in archive');
    const dest = path.join(binDir, 'laptop-health-check');
    fs.copyFileSync(found, dest);
    fs.chmodSync(dest, 0o755);
    // Keep the installed footprint small: only the runnable binary is needed.
    fs.rmSync(downloadPath, { force: true });
    fs.rmSync(extractDir, { recursive: true, force: true });
  }

  log('Installed successfully.');
  log('Run: laptop-health-check');
}

main().catch((e) => fail(e.message));