/* Qaitbay Citadel close-up: the fort and lighthouse tower on its spit, breakwater tetrapods with spray,
   fishing boats, and anglers on the stone quay. */
(function(){
'use strict';
const K=window.AlxKit,W=K.W,H=K.H,TAU=K.TAU,LG=K.LG,RG=K.RG,rr=K.rr,rnd=K.rnd,GR=K.GROUND;
const HOR=500,FS=1.45,FX=640,FY=690;       // horizon, fort scale, fort origin (base-coordinate 0,0 -> FX,FY)
// fort art is drawn in the original local coordinates (x 1440..1920, y 0 = waterline) and mapped with FX/FY/FS
const OX=1440;
const fp=(x,y)=>[FX+(x-OX)*FS,FY+y*FS];
let L={},lit=[],spray=[],ready=false;
const boats=[{x:300,y:610,d:1,sp:4,s:.8,c:'#c0563a'},{x:1620,y:640,d:-1,sp:5,s:1.0,c:'#2f7fb0'},{x:900,y:572,d:1,sp:6,s:.6,c:'#d6a022'}];
const anglers=[];{const r=rnd(33);for(let i=0;i<6;i++)anglers.push({x:360+i*250+r()*90,ph:r()*6,h:46+r()*6,c:['#3b3f4a','#6a3f3f','#2f4a5a','#5a4a3c'][i%4],rod:i%2?-1:1,bob:r()*6});}
const tetra=[];

function merlons(x,px,py,w,mw,mh,gap,col){x.fillStyle=col;for(let i=0;i+mw<=w;i+=mw+gap)x.fillRect(px+i,py-mh,mw,mh+1);}

function drawFort(x){
  const r=rnd(33),HORl=0;
  x.save();x.translate(FX-OX*FS,FY);x.scale(FS,FS);
  // sandy spit
  x.beginPath();x.moveTo(1300,8);x.bezierCurveTo(1400,-30,1700,-34,1920,-20);x.bezierCurveTo(1985,-10,1985,100,1900,130);
  x.bezierCurveTo(1700,140,1500,120,1420,78);x.bezierCurveTo(1360,48,1320,30,1300,8);x.closePath();
  x.fillStyle=LG(x,0,-20,0,130,[[0,'#e2d1a0'],[1,'#a58f62']]);x.fill();
  for(let i=0;i<110;i++){const px=1340+r()*580,py=10+r()*110;x.fillStyle=r()<.5?'rgba(110,90,55,.35)':'rgba(255,240,200,.35)';x.beginPath();x.ellipse(px,py,5+r()*11,3+r()*5,r()*3,0,TAU);x.fill();}
  const wl=1440,ww=480,wt=-108,wh=124;
  x.fillStyle=LG(x,wl,0,wl+ww,0,[[0,'#ecdcae'],[.6,'#dcc99a'],[1,'#bda878']]);x.fillRect(wl,wt,ww,wh);
  x.fillStyle='rgba(90,70,40,.20)';for(let yy=wt+16;yy<wt+wh;yy+=18)x.fillRect(wl,yy,ww,1.5);
  for(let i=0;i<60;i++)x.fillRect(wl+r()*ww,wt+(r()*7|0)*18+4,1.5,14);
  x.fillStyle=LG(x,0,wt+wh-30,0,wt+wh,[[0,'rgba(60,40,20,0)'],[1,'rgba(60,40,20,.35)']]);x.fillRect(wl,wt+wh-30,ww,30);
  merlons(x,wl,wt,ww,16,16,10,'#e4d3a4');x.fillStyle='rgba(90,70,40,.25)';x.fillRect(wl,wt,ww,3);
  x.fillStyle='#3d2e20';x.beginPath();x.moveTo(1590,16);x.lineTo(1590,-34);x.arc(1612,-34,22,Math.PI,0);x.lineTo(1634,16);x.fill();
  x.strokeStyle='#bda878';x.lineWidth=5;x.beginPath();x.arc(1612,-34,26,Math.PI,0);x.stroke();
  x.fillStyle='#4a3a2a';for(const sx of [1480,1530,1700,1760,1830,1880])x.fillRect(sx,wt+40,5,26);
  const kx=1572,kw=180,kt=-300,kb=-90;
  x.fillStyle=LG(x,kx,0,kx+kw,0,[[0,'#f0e0b2'],[.62,'#e2cf9e'],[.63,'#c9b484'],[1,'#b09a6c']]);x.fillRect(kx,kt,kw,kb-kt);
  x.fillStyle='rgba(90,70,40,.16)';for(let yy=kt+14;yy<kb;yy+=18)x.fillRect(kx,yy,kw,1.5);
  merlons(x,kx,kt,kw,16,16,10,'#e8d8aa');
  for(const tx of [1544,1730]){x.fillStyle=LG(x,tx,0,tx+46,0,[[0,'#ecdcae'],[.7,'#d5c190'],[1,'#b09a6c']]);x.fillRect(tx,kt-26,46,kb-kt+26);merlons(x,tx,kt-26,46,10,14,6,'#e8d8aa');x.fillStyle='#4a3a2a';x.fillRect(tx+20,kt+8,6,24);}
  for(const [wx,wy] of [[1600,kt+44],[1648,kt+44],[1696,kt+44],[1622,kt+104],[1672,kt+104]]){
    x.fillStyle='#46361f';x.beginPath();x.moveTo(wx,wy+30);x.lineTo(wx,wy+10);x.arc(wx+9,wy+10,9,Math.PI,0);x.lineTo(wx+18,wy+30);x.fill();
    x.strokeStyle='#bda878';x.lineWidth=3;x.beginPath();x.arc(wx+9,wy+10,12,Math.PI,0);x.stroke();}
  const tx0=1628,tw=60,tt=kt-110;
  x.fillStyle=LG(x,tx0,0,tx0+tw,0,[[0,'#efe0b4'],[.65,'#dcc99a'],[1,'#b09a6c']]);x.fillRect(tx0,tt,tw,kt-tt+4);
  x.fillStyle='#c9b484';x.fillRect(tx0-6,tt+30,tw+12,8);x.fillRect(tx0-6,tt-6,tw+12,8);
  x.fillStyle='#46361f';x.beginPath();x.moveTo(tx0+20,tt+26);x.lineTo(tx0+20,tt+8);x.arc(tx0+30,tt+8,10,Math.PI,0);x.lineTo(tx0+40,tt+26);x.fill();
  x.fillStyle=LG(x,tx0,0,tx0+tw,0,[[0,'#8fc9bc'],[1,'#4f9488']]);x.beginPath();x.arc(tx0+30,tt-6,34,Math.PI,0);x.fill();
  x.fillStyle='#d9c88a';x.fillRect(tx0+29,tt-72,3,14);
  x.restore();
  // lit windows (screen coordinates) for night
  lit=[];for(const [wx,wy] of [[1600,-256],[1648,-256],[1696,-256],[1622,-196],[1672,-196]]){const p=fp(wx+2,wy+8);lit.push([p[0],p[1],14*FS,24*FS]);}
}

function build(q,env){
  const [a,ax]=K.layer(q),[b,bx]=K.layer(q),[c3,cx]=K.layer(q);L.sea=a;L.fort=b;L.fore=c3;
  const r=rnd(4);
  ax.fillStyle=LG(ax,0,HOR,0,GR,[[0,'#9bd6f0'],[.2,'#58b0e0'],[.6,'#2f88c8'],[1,'#1d5c98']]);ax.fillRect(0,HOR,W,GR-HOR);
  ax.fillStyle=LG(ax,0,HOR,0,HOR+30,[[0,'rgba(255,255,255,.55)'],[1,'rgba(255,255,255,0)']]);ax.fillRect(0,HOR,W,30);
  // far hazy city on the left horizon (Anfoushi / Eastern Harbour skyline)
  for(let x=0;x<560;x+=22+r()*28){const h=16+r()*44;ax.fillStyle=`rgba(196,210,222,${.45+r()*.2})`;ax.fillRect(x,HOR-h,20+r()*16,h+2);}
  ax.fillStyle='rgba(205,220,232,.7)';ax.fillRect(0,HOR-3,560,5);
  drawFort(bx);
  // foreground: breakwater of tetrapods, quay wall, quay top (walkable strip)
  tetra.length=0;
  for(let px=-30,row=0;px<W+60;px+=58+r()*30,row++){const py=800+r()*40,s=24+r()*14;tetra.push([px,py,s,r()*3]);}
  tetra.sort((p,q2)=>p[1]-q2[1]);
  cx.fillStyle=LG(cx,0,770,0,GR-10,[[0,'#7a8088'],[1,'#5c6168']]);cx.fillRect(0,832,W,50);
  for(const [px,py,s,rot] of tetra){cx.save();cx.translate(px,py);cx.rotate(rot);cx.lineCap='round';
    for(const an of [0,2.1,4.2]){cx.strokeStyle=r()<.5?'#8a929c':'#9aa2ac';cx.lineWidth=s*.85;cx.beginPath();cx.moveTo(0,0);cx.lineTo(Math.cos(an)*s*1.05,Math.sin(an)*s*1.05);cx.stroke();}
    cx.strokeStyle='rgba(255,255,255,.35)';cx.lineWidth=2;cx.beginPath();cx.moveTo(-s*.4,-s*.4);cx.lineTo(s*.8,-s*.7);cx.stroke();cx.restore();}
  // quay wall (stone courses) and top
  cx.fillStyle=LG(cx,0,876,0,GR,[[0,'#d9ccaa'],[1,'#a99a78']]);cx.fillRect(0,876,W,GR-876);
  for(let row=0,yy=880;yy<GR;row++,yy+=14){cx.fillStyle='rgba(60,45,25,.16)';cx.fillRect(0,yy,W,1.5);for(let bx2=(row%2)*54;bx2<W;bx2+=108)cx.fillRect(bx2,yy,1.5,14);}
  cx.fillStyle=LG(cx,0,868,0,882,[[0,'#f7edcf'],[1,'#e1d4b0']]);cx.fillRect(0,868,W,14);
  K.promenade(cx,GR,'#dcd3b8','#cdc2a4',11);
  // bollards and lamps
  for(let x=140;x<W;x+=260){cx.fillStyle='#3a3f48';rr(cx,x,GR-22,14,22,4);cx.fill();cx.fillStyle='#575d68';cx.fillRect(x-3,GR-24,20,5);}
  L.lamps=[];for(const lx of [560,1260,1800])L.lamps.push(K.lamp(cx,lx,GR,770,lx<1000?1:-1));
  // fort reflection streaks are drawn live. ready.
  ready=true;
}

function draw(c,env){
  if(!ready)return;
  const t=env.t,DT=env.DT,wd=env.st.wd;
  c.drawImage(L.sea,0,0,W,H);
  K.waves(c,t,env,HOR+14,830,{lines:15,amp:1});
  c.drawImage(L.fort,0,0,W,H);
  // foam around the spit
  c.save();c.strokeStyle='rgba(255,255,255,.65)';c.lineWidth=4;c.setLineDash([22,16]);c.lineDashOffset=-t*10;c.beginPath();
  const a0=fp(1900,128),a1=fp(1700,138),a2=fp(1500,118),a3=fp(1420,76),a4=fp(1360,46),a5=fp(1320,30),a6=fp(1300,8);
  c.moveTo(FX+(1900-OX)*FS,FY+128*FS);c.bezierCurveTo(...a1,...a2,...a3);c.bezierCurveTo(...a4,...a5,...a6);c.stroke();c.restore();
  // flag
  const fl=fp(1658,-392);c.fillStyle='#d9433b';c.beginPath();c.moveTo(fl[0],fl[1]);
  for(let i=0;i<=30;i+=5)c.lineTo(fl[0]+i*1.6*FS,fl[1]+Math.sin(t*4+i*.3)*3);
  for(let i=30;i>=0;i-=5)c.lineTo(fl[0]+i*1.6*FS,fl[1]+20*FS+Math.sin(t*4+i*.3)*3);c.fill();
  c.strokeStyle='#3c3f4a';c.lineWidth=3;c.beginPath();c.moveTo(fl[0],fl[1]-4);c.lineTo(fl[0],fl[1]+36*FS);c.stroke();
  for(const b of boats){b.x+=b.d*b.sp*DT*3;if(b.x>W+120)b.x=-120;if(b.x<-120)b.x=W+120;K.boat(c,b.x,b.y,b.d,b.s,t,b.c);}
  c.drawImage(L.fore,0,0,W,H);
  // spray bursting on the tetrapods (more with wind/storm)
  const rate=(.5+wd/12+(env.st.storm?3:0)+env.st.rn)*DT;
  if(Math.random()<rate*1.4){const tp=tetra[Math.random()*tetra.length|0];spray.push({x:tp[0]+(Math.random()-.5)*30,y:tp[1]-8,a:0,s:.6+Math.random()*(.8+wd/30)});}
  for(let i=spray.length-1;i>=0;i--){const s=spray[i];s.a+=DT*1.4;if(s.a>1){spray.splice(i,1);continue;}
    c.fillStyle=`rgba(255,255,255,${.7*(1-s.a)})`;for(let k=0;k<6;k++){const an=-Math.PI/2+(k-2.5)*.38,d=s.a*46*s.s;c.beginPath();c.arc(s.x+Math.cos(an)*d,s.y+Math.sin(an)*d+s.a*s.a*30,(5-s.a*3)*s.s,0,TAU);c.fill();}}
  // anglers on the quay
  for(const g of anglers){const x=g.x,y=GR+4,sway=Math.sin(t*.8+g.ph)*.03;
    c.save();c.translate(x,y);c.scale(g.rod,1);
    c.fillStyle=g.c;c.strokeStyle=g.c;c.lineCap='round';c.lineWidth=g.h*.1;
    c.beginPath();c.moveTo(-3,-g.h*.5);c.lineTo(-5,0);c.moveTo(3,-g.h*.5);c.lineTo(6,0);c.stroke();
    rr(c,-g.h*.14,-g.h*.86,g.h*.28,g.h*.4,5);c.fill();c.beginPath();c.arc(0,-g.h*.95,g.h*.1,0,TAU);c.fill();
    // rod and line
    const rx=g.h*1.3,ry=-g.h*1.3+Math.sin(t*1.7+g.ph)*2;c.strokeStyle='#3c2a1c';c.lineWidth=2;c.beginPath();c.moveTo(4,-g.h*.7);c.lineTo(rx,ry);c.stroke();
    c.strokeStyle='rgba(240,240,240,.7)';c.lineWidth=1;c.beginPath();c.moveTo(rx,ry);c.quadraticCurveTo(rx+14,-20,rx+10,-GR+GR-10+Math.sin(t*2+g.bob)*2);c.stroke();
    c.restore();}
}

function lights(c,env){
  const n=env.n,t=env.t,p=env.p;c.globalAlpha=Math.min(1,n*(1-p*.3));
  c.fillStyle='#ffd878';for(const w of lit)rr(c,w[0],w[1],w[2],w[3],6),c.fill();
  c.globalCompositeOperation='lighter';
  const lan=fp(1658,-418);
  // lighthouse lantern + rotating beam
  K.glow(c,lan[0],lan[1],220,'255,230,140',.9);
  const a=Math.sin(t*.6)*1.1;c.save();c.translate(lan[0],lan[1]);
  const dir=Math.cos(a)>=0?1:-1,len=900*Math.abs(Math.cos(a))+200;
  c.fillStyle=LG(c,0,0,dir*len,0,[[0,'rgba(255,240,170,.5)'],[1,'rgba(255,240,170,0)']]);c.beginPath();c.moveTo(0,0);c.lineTo(dir*len,-50);c.lineTo(dir*len,70);c.fill();c.restore();
  for(const l of L.lamps){K.glow(c,l[0],l[1],200,'255,225,140',.7);c.save();c.translate(l[0],GR+36);c.scale(1,.28);K.glow(c,0,0,170,'255,225,150',.5);c.restore();}
  // fort wall wash + reflection on water
  c.fillStyle=LG(c,0,FY-80,0,FY+30,[[0,'rgba(255,215,140,0)'],[1,'rgba(255,215,140,.25)']]);c.fillRect(FX,FY-100,480*FS,130);
  c.fillStyle=LG(c,0,FY+30,0,FY+200,[[0,'rgba(255,215,140,.18)'],[1,'rgba(255,215,140,0)']]);c.fillRect(FX+120,FY+30,500,170);
  for(let i=0;i<10;i++){c.fillStyle='rgba(255,230,170,.2)';c.fillRect(FX+200+i*50+Math.sin(t*1.4+i)*5,FY+120+i*6,24,2);}
}

window.registerScene({id:'qaitbay',title:'Qaitbay Citadel',build,draw,lights});
})();
