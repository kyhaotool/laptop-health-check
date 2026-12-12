#!/usr/bin/env node
const { spawnSync, spawn } = require('child_process');
const path = require('path');
const fs = require('fs');
const isWin = process.platform === 'win32';
const vendorDir = path.join(__dirname, '..', 'vendor');
const bin = path.join(vendorDir, isWin ? 'laptop-health-check.exe' : 'laptop-health-check');

function install() {
  const installer = path.join(__dirname, '..', 'install.js');
  if (!fs.existsSync(installer)) {
    console.error('[laptop-health-check] Missing installer. Reinstall with:');
    console.error('  npm uninstall -g laptop-health-check');
    console.error('  npm i -g github:kyhaotool/laptop-health-check#main');
    process.exit(1);
  }
  const r = spawnSync(process.execPath, [installer], { stdio: 'inherit' });
  if (r.status !== 0) process.exit(r.status || 1);
}

if (!fs.existsSync(bin)) {
  console.log('[laptop-health-check] Binary chưa có, đang tải...');
  install();
}

if (!fs.existsSync(bin)) {
  console.error('[laptop-health-check] Binary not found. Download manually: https://github.com/kyhaotool/laptop-health-check/releases/latest');
  process.exit(1);
}

const child = spawn(bin, process.argv.slice(2), { stdio: 'inherit' });
child.on('exit', (code) => process.exit(code ?? 0));
child.on('error', (err) => { console.error(err.message); process.exit(1); });
