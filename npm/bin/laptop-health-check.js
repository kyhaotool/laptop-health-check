#!/usr/bin/env node
const { spawn } = require('child_process');
const path = require('path');
const fs = require('fs');

const isWin = process.platform === 'win32';
const bin = path.join(__dirname, '..', 'vendor', isWin ? 'laptop-health-check.exe' : 'laptop-health-check');

if (!fs.existsSync(bin)) {
  console.error('[laptop-health-check] Binary not found. Try reinstalling:');
  console.error('  npm i -g github:kyhaotool/laptop-health-check');
  console.error('Or download manually: https://github.com/kyhaotool/laptop-health-check/releases/latest');
  process.exit(1);
}

const child = spawn(bin, process.argv.slice(2), { stdio: 'inherit', detached: false });
child.on('exit', (code) => process.exit(code ?? 0));
child.on('error', (err) => {
  console.error('[laptop-health-check] Failed to start:', err.message);
  process.exit(1);
});