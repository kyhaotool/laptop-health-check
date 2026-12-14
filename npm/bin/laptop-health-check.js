#!/usr/bin/env node
// SPDX-License-Identifier: MIT
// Copyright (c) 2026 kyhaotool and contributors.
const { spawnSync, spawn } = require('child_process');
const path = require('path');
const fs = require('fs');

const isWin = process.platform === 'win32';
const bin = path.join(__dirname, '..', 'vendor', isWin ? 'laptop-health-check.exe' : 'laptop-health-check');

function install() {
  const installer = path.join(__dirname, '..', 'install.js');
  if (!fs.existsSync(installer)) {
    console.error('[laptop-health-check] Missing installer. Reinstall with:');
    console.error('  npm uninstall -g laptop-health-check');
    console.error('  npm i -g --allow-git=all github:kyhaotool/laptop-health-check');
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
  console.error('[laptop-health-check] Binary not found. Download manually:');
  console.error('  https://github.com/kyhaotool/laptop-health-check/releases/latest');
  process.exit(1);
}

const child = spawn(bin, process.argv.slice(2), { stdio: 'inherit', detached: false });
child.on('exit', (code) => process.exit(code ?? 0));
child.on('error', (err) => {
  console.error('[laptop-health-check] Failed to start:', err.message);
  process.exit(1);
});
