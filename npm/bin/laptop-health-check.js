#!/usr/bin/env node
const { spawn } = require('child_process');
const path = require('path'); const fs=require('fs');
const isWin=process.platform==='win32';
const bin=path.join(__dirname,'..','vendor',isWin?'laptop-health-check.exe':'laptop-health-check');
if(!fs.existsSync(bin)){ console.error('Binary not found. Reinstall: npm i -g github:kyhaotool/laptop-health-check'); process.exit(1); }
const child=spawn(bin,process.argv.slice(2),{stdio:'inherit'});
child.on('exit',c=>process.exit(c??0));
child.on('error',e=>{ console.error(e.message); process.exit(1); });
