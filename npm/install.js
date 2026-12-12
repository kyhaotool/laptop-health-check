#!/usr/bin/env node
const fs = require('fs');
const path = require('path');
const https = require('https');
const { execSync } = require('child_process');
const REPO = 'kyhaotool/laptop-health-check';
const VERSION = process.env.LAPTOP_HEALTH_CHECK_VERSION || 'v1.0.3';
const FALLBACK_VERSION = 'v1.0.1';
function log(msg){ console.log(`[laptop-health-check] ${msg}`); }
function fail(msg){ console.error(`[laptop-health-check] ${msg}`); process.exit(1); }
function assetName(version){
  const ver = version.replace(/^v/,'');
  if (process.platform === 'win32') return `laptop-health-check-${ver}-windows-x64.exe`;
  if (process.platform === 'linux') return `laptop-health-check-${ver}-linux-x86_64.tar.gz`;
  return null;
}
function download(url,dest,redirects=0){
  return new Promise((resolve,reject)=>{
    if(redirects>5) return reject(new Error('Too many redirects'));
    const mod=url.startsWith('http:')?require('http'):https;
    mod.get(url,{headers:{'User-Agent':'laptop-health-check-npm'}},(res)=>{
      if(res.statusCode>=300&&res.statusCode<400&&res.headers.location){res.resume();return resolve(download(res.headers.location,dest,redirects+1));}
      if(res.statusCode!==200){res.resume();return reject(new Error(`HTTP ${res.statusCode}`));}
      const f=fs.createWriteStream(dest); res.pipe(f); f.on('finish',()=>f.close(resolve)); f.on('error',e=>{try{fs.unlinkSync(dest);}catch{} reject(e);});
    }).on('error',reject);
  });
}
(async()=>{
  const versions = [VERSION, FALLBACK_VERSION].filter((v,i,a)=>a.indexOf(v)===i);
  const binDir=path.join(__dirname,'vendor'); fs.mkdirSync(binDir,{recursive:true});
  const isWin=process.platform==='win32';
  let ok=false;
  for (const version of versions) {
    const name=assetName(version); if(!name) fail(`Unsupported platform: ${process.platform}`);
    const url=`https://github.com/${REPO}/releases/download/${version}/${name}`;
    const dl=path.join(binDir,name);
    log(`Downloading ${url}`);
    try{ await download(url,dl); ok=true;
      if (isWin) { fs.copyFileSync(dl,path.join(binDir,'laptop-health-check.exe')); }
      else {
        const ex=path.join(binDir,'extract'); fs.rmSync(ex,{recursive:true,force:true}); fs.mkdirSync(ex,{recursive:true});
        execSync(`tar -xzf "${dl}" -C "${ex}"`,{stdio:'inherit'});
        const walk=d=>{ for(const e of fs.readdirSync(d,{withFileTypes:true})){ const p=path.join(d,e.name); if(e.isFile()&&e.name==='laptop-health-check') return p; if(e.isDirectory()){const r=walk(p); if(r) return r;} } return null; };
        const found=walk(ex); if(!found) fail('Binary not found'); const dest=path.join(binDir,'laptop-health-check'); fs.copyFileSync(found,dest); fs.chmodSync(dest,0o755);
      }
      break;
    } catch(e){ log(`Không tải được ${version} (${e.message}).`); }
  }
  if(!ok){ log(`Cài binary thất bại. Tải thủ công: https://github.com/${REPO}/releases/latest`); process.exit(0); }
  log('Installed. Run: laptop-health-check');
})().catch(e=>fail(e.message));
