/* Aerial view of Alexandria seen from a high terrace: Eastern Harbour, the Corniche curve, Qaitbay on its spit,
   the Bibliotheca disc, the city grid. North is up. Cars and trams move on the Corniche. */
(function(){
'use strict';
const K=window.AlxKit,W=K.W,H=K.H,TAU=K.TAU,LG=K.LG,RG=K.RG,rr=K.rr,rnd=K.rnd,GR=K.GROUND;
const MAPB=872;                 // map ends here; the terrace railing and floor sit below
let L={},pathPts=[],lampPts=[],blocksLit=[],ready=false;

function catmull(P,seg){const o=[];for(let i=0;i<P.length-1;i++){const p0=P[Math.max(0,i-1)],p1=P[i],p2=P[i+1],p3=P[Math.min(P.length-1,i+2)];
  for(let s=0;s<seg;s++){const t=s/seg,t2=t*t,t3=t2*t;o.push([.5*((2*p1[0])+(-p0[0]+p2[0])*t+(2*p0[0]-5*p1[0]+4*p2[0]-p3[0])*t2+(-p0[0]+3*p1[0]-3*p2[0]+p3[0])*t3),
    .5*((2*p1[1])+(-p0[1]+p2[1])*t+(2*p0[1]-5*p1[1]+4*p2[1]-p3[1])*t2+(-p0[1]+3*p1[1]-3*p2[1]+p3[1])*t3)]);}}
  o.push(P[P.length-1]);return o;}
function offset(pts,d){return pts.map((p,i)=>{const a=pts[Math.max(0,i-1)],b=pts[Math.min(pts.length-1,i+1)];let tx=b[0]-a[0],ty=b[1]-a[1];const l=Math.hypot(tx,ty)||1;tx/=l;ty/=l;return [p[0]-ty*d,p[1]+tx*d];});}
function strokePath(x,pts){x.beginPath();pts.forEach((p,i)=>i?x.lineTo(p[0],p[1]):x.moveTo(p[0],p[1]));x.stroke();}
function pathLen(pts){const c=[0];for(let i=1;i<pts.length;i++)c.push(c[i-1]+Math.hypot(pts[i][0]-pts[i-1][0],pts[i][1]-pts[i-1][1]));return c;}
function atLen(pts,cum,s){s=Math.max(0,Math.min(cum[cum.length-1]-.001,s));let lo=0,hi=cum.length-1;while(hi-lo>1){const m=(lo+hi)>>1;if(cum[m]<=s)lo=m;else hi=m;}
  const f=(s-cum[lo])/((cum[hi]-cum[lo])||1),a=pts[lo],b=pts[hi];return [a[0]+(b[0]-a[0])*f,a[1]+(b[1]-a[1])*f,Math.atan2(b[1]-a[1],b[0]-a[0])];}

// coastline (west to east): leaves the left edge, runs to the Qaitbay spit, round its tip, then along the bay
const COAST=[[-40,650],[160,636],[360,622],[500,606],[540,520],[580,420],[640,330],[722,292],[800,330],[850,420],[890,520],[990,600],[1160,642],[1340,636],[1500,596],[1660,540],[1800,486],[1960,440]];
const ROADC=[[-60,716],[160,706],[360,696],[560,684],[760,670],[960,676],[1160,694],[1340,708],[1500,790],[1660,716],[1800,648],[1980,596]];
const BREAK=[[772,300],[900,286],[1060,306],[1220,356],[1360,430],[1470,520]];
const cars=[];{const r=rnd(19);for(let i=0;i<46;i++)cars.push({s:r(),sp:(.012+r()*.012)*(i%2?1:-1),lane:i%2,c:['#c0392b','#e8e8ec','#2e4f8f','#f2c14e','#222831','#d9d9de','#3c8f5a','#d0d0d0'][r()*8|0]});}
const trams=[{s:0,dir:1,col:'#3a6fc4'},{s:.6,dir:-1,col:'#f2b82e'}];
const boats=[];{const r=rnd(61);for(let i=0;i<5;i++)boats.push({u:r(),sp:(.004+r()*.006)*(i%2?1:-1),rx:150+r()*180,ry:50+r()*60,cx:1100+(r()-.5)*140,cy:470+r()*20,s:.7+r()*.5});}
const ship={x:200,y:140,sp:7};
const shadowsC=[];{const r=rnd(81);for(let i=0;i<7;i++)shadowsC.push({x:r()*W,y:r()*MAPB,r:120+r()*160,sp:6+r()*8});}

function build(q,env){
  const [a,ax]=K.layer(q),[b,bx]=K.layer(q),[c3,cx3]=K.layer(q);L.sea=a;L.land=b;L.fore=c3;
  const r=rnd(5);blocksLit=[];
  const coast=catmull(COAST,18);pathPts=coast;
  // ---------- water
  ax.fillStyle=LG(ax,0,0,0,MAPB,[[0,'#1b5f9c'],[.45,'#2a82c0'],[1,'#47b0d8']]);ax.fillRect(0,0,W,H);
  ax.save();ax.globalAlpha=.8;ax.fillStyle=RG(ax,1090,470,20,520,[[0,'#6fd0d8'],[.55,'#4cb4d6'],[1,'rgba(60,150,200,0)']]);ax.fillRect(0,0,W,MAPB);ax.restore();
  ax.lineCap='round';ax.lineJoin='round';
  for(const [w,al,col] of [[90,.16,'200,245,240'],[54,.2,'210,248,242'],[26,.28,'230,252,246']]){ax.strokeStyle=`rgba(${col},${al})`;ax.lineWidth=w;strokePath(ax,coast);}
  for(let i=0;i<60;i++){const p=coast[r()*coast.length|0];ax.fillStyle='rgba(235,230,190,.25)';ax.beginPath();ax.ellipse(p[0]+(r()-.5)*40,p[1]-8-r()*28,8+r()*16,3+r()*5,r(),0,TAU);ax.fill();}
  const brk=catmull(BREAK,16);
  ax.strokeStyle='rgba(30,70,100,.3)';ax.lineWidth=26;strokePath(ax,brk);
  ax.strokeStyle='#a9a396';ax.lineWidth=18;strokePath(ax,brk);
  ax.strokeStyle='#cfc8b6';ax.lineWidth=7;strokePath(ax,brk);
  ax.fillStyle='#8c8678';for(const p of brk){for(let k=0;k<3;k++){ax.beginPath();ax.arc(p[0]+(r()-.5)*18,p[1]+(r()-.5)*18,3+r()*3,0,TAU);ax.fill();}}
  // ---------- land
  const land=new Path2D();L.landP=land;coast.forEach((p,i)=>i?land.lineTo(p[0],p[1]):land.moveTo(p[0],p[1]));land.lineTo(W+40,H);land.lineTo(-40,H);land.closePath();
  bx.save();bx.clip(land);
  bx.fillStyle=LG(bx,0,300,0,MAPB,[[0,'#d8cfae'],[1,'#cbbf98']]);bx.fillRect(0,0,W,H);
  bx.save();bx.translate(900,800);bx.rotate(-.2);
  const roadW=14,roofs=['#efe6cf','#e4d4b0','#f2dcc0','#dcc6a0','#e9ddc6','#ccb892','#d9e4de'];
  for(let gy=-900;gy<700;gy+=64+roadW){for(let gx=-1500;gx<1700;gx+=80+roadW){
    const w=80-r()*10,h=64-r()*8;
    if(r()<.07){bx.fillStyle='#8fb872';bx.fillRect(gx,gy,w,h);for(let k=0;k<26;k++){bx.fillStyle=r()<.5?'#4f9a54':'#68ae5e';bx.beginPath();bx.arc(gx+r()*w,gy+r()*h,4+r()*4,0,TAU);bx.fill();}continue;}
    const nb=1+(r()*3|0);for(let k=0;k<nb;k++){const bw=(w-6)/nb,bh=h-6-r()*14,bxx=gx+3+k*bw,byy=gy+3+r()*6;
      bx.fillStyle='rgba(60,45,30,.28)';bx.fillRect(bxx+6,byy+7,bw-2,bh);
      bx.fillStyle=roofs[r()*roofs.length|0];bx.fillRect(bxx,byy,bw-2,bh);
      bx.fillStyle='rgba(255,255,255,.35)';bx.fillRect(bxx,byy,bw-2,2);bx.fillStyle='rgba(90,70,40,.22)';bx.fillRect(bxx+bw*.15,byy+bh*.2,bw*.4,bh*.3);}
    blocksLit.push([gx,gy,w,h]);}}
  bx.restore();bx.restore();
  // Corniche: sea wall, promenade, road, tram tracks
  const road=catmull(ROADC,16),prom=offset(coast,13),track=offset(road,40);
  // coastal strip (coast .. road): lawn and sand over the city blocks, incl. the whole Qaitbay spit
  const strip=new Path2D();coast.forEach((p,i)=>i?strip.lineTo(p[0],p[1]):strip.moveTo(p[0],p[1]));for(let i=road.length-1;i>=0;i--)strip.lineTo(road[i][0],road[i][1]-30);strip.closePath();
  bx.save();bx.clip(strip);bx.fillStyle=LG(bx,0,300,0,760,[[0,'#dccf9e'],[1,'#c9cf92']]);bx.fillRect(0,0,W,H);
  for(let i=0;i<420;i++){const x=r()*W,y=250+r()*520;bx.fillStyle=r()<.5?'rgba(80,140,70,.45)':'rgba(240,225,170,.5)';bx.beginPath();bx.ellipse(x,y,6+r()*20,3+r()*8,r(),0,TAU);bx.fill();}
  bx.restore();
  bx.lineCap='butt';bx.lineJoin='round';
  bx.strokeStyle='#efe4c2';bx.lineWidth=8;strokePath(bx,coast);
  bx.strokeStyle='#d6c9a2';bx.lineWidth=18;strokePath(bx,prom);
  bx.strokeStyle='#c0b690';bx.setLineDash([3,14]);bx.lineWidth=2;strokePath(bx,prom);bx.setLineDash([]);
  // spur road out to the citadel
  bx.strokeStyle='#8d8f98';bx.lineWidth=28;bx.beginPath();bx.moveTo(722,676);bx.lineTo(722,350);bx.stroke();bx.strokeStyle='#585d68';bx.lineWidth=22;bx.stroke();
  bx.strokeStyle='rgba(255,255,255,.5)';bx.lineWidth=1.6;bx.setLineDash([12,12]);bx.stroke();bx.setLineDash([]);
  bx.strokeStyle='#8d8f98';bx.lineWidth=58;strokePath(bx,road);
  bx.strokeStyle='#50555f';bx.lineWidth=48;strokePath(bx,road);
  bx.strokeStyle='rgba(255,255,255,.55)';bx.lineWidth=2;bx.setLineDash([16,14]);strokePath(bx,road);bx.setLineDash([]);
  bx.strokeStyle='#6a6458';bx.lineWidth=20;strokePath(bx,track);bx.strokeStyle='#8a8478';bx.lineWidth=14;strokePath(bx,track);
  bx.strokeStyle='#4a4640';bx.lineWidth=2;strokePath(bx,offset(track,-3.5));strokePath(bx,offset(track,3.5));
  L.road=road;L.track=track;L.roadCum=pathLen(road);L.trackCum=pathLen(track);
  for(let i=4;i<prom.length-4;i+=14){const p=prom[i];bx.fillStyle='rgba(30,50,20,.3)';bx.beginPath();bx.arc(p[0]+3,p[1]+4,7,0,TAU);bx.fill();bx.fillStyle='#2f8a3a';bx.beginPath();bx.arc(p[0],p[1],6,0,TAU);bx.fill();bx.fillStyle='#43a64d';bx.beginPath();bx.arc(p[0]-1.5,p[1]-1.5,3.2,0,TAU);bx.fill();}
  lampPts=[];for(let i=2;i<road.length-2;i+=12){const o=offset([road[i-1],road[i],road[i+1]],-26)[1];lampPts.push(o);}
  L.strip=strip;L.cityClip=new Path2D();L.cityClip.addPath(L.landP);L.cityClip.addPath(strip);
  for(const p of lampPts){bx.fillStyle='#e7dfa8';bx.beginPath();bx.arc(p[0],p[1],2,0,TAU);bx.fill();}
  // ---------- Qaitbay citadel on the spit tip
  const qx=722,qy=316;
  bx.fillStyle='rgba(60,45,30,.3)';bx.fillRect(qx-34+7,qy-30+8,78,64);
  bx.fillStyle=LG(bx,qx-38,qy-34,qx+40,qy+34,[[0,'#f0e3b8'],[1,'#d6c598']]);bx.fillRect(qx-38,qy-34,78,66);
  bx.strokeStyle='#bba97a';bx.lineWidth=3;bx.strokeRect(qx-38,qy-34,78,66);
  for(const [dx,dy] of [[-38,-34],[40,-34],[-38,32],[40,32]]){bx.fillStyle='#e6d6a6';bx.beginPath();bx.arc(qx+dx,qy+dy,11,0,TAU);bx.fill();bx.strokeStyle='#bba97a';bx.lineWidth=2;bx.stroke();}
  bx.fillStyle='#e8d9ac';bx.fillRect(qx-18,qy-14,38,30);bx.strokeStyle='#bba97a';bx.strokeRect(qx-18,qy-14,38,30);
  bx.fillStyle='#f4ebc8';bx.beginPath();bx.arc(qx+1,qy+1,11,0,TAU);bx.fill();bx.fillStyle='#4f9488';bx.beginPath();bx.arc(qx+1,qy+1,6,0,TAU);bx.fill();
  L.qx=qx;L.qy=qy;
  // ---------- Bibliotheca Alexandrina (disc)
  const bxx=1500,byy=676;
  bx.fillStyle='#e6ddc4';bx.beginPath();bx.ellipse(bxx,byy+4,112,66,0,0,TAU);bx.fill();
  bx.fillStyle='#5aa8cf';bx.beginPath();bx.ellipse(bxx-6,byy+36,90,20,0,0,TAU);bx.fill();
  bx.fillStyle='rgba(60,45,30,.3)';bx.beginPath();bx.ellipse(bxx+14,byy+8,80,54,0,0,TAU);bx.fill();
  bx.fillStyle='#9aa6b2';bx.beginPath();bx.ellipse(bxx,byy-2,78,54,0,0,TAU);bx.fill();
  bx.fillStyle=LG(bx,bxx-80,byy-60,bxx+80,byy+50,[[0,'#f4f7f9'],[1,'#8c98a4']]);bx.beginPath();bx.ellipse(bxx,byy-8,72,50,0,0,TAU);bx.fill();
  bx.strokeStyle='rgba(60,75,90,.4)';bx.lineWidth=1.4;for(let i=0;i<20;i++){const an=i/20*TAU;bx.beginPath();bx.moveTo(bxx,byy-8);bx.lineTo(bxx+Math.cos(an)*72,byy-8+Math.sin(an)*50);bx.stroke();}
  for(let s=.3;s<1;s+=.28){bx.beginPath();bx.ellipse(bxx,byy-8,72*s,50*s,0,0,TAU);bx.stroke();}
  bx.fillStyle='rgba(110,170,205,.55)';bx.beginPath();bx.ellipse(bxx-14,byy-26,48,16,-.1,0,TAU);bx.fill();
  bx.fillStyle='#c4cbd2';bx.beginPath();bx.arc(bxx-130,byy+22,20,0,TAU);bx.fill();bx.fillStyle='#e8edf0';bx.beginPath();bx.arc(bxx-133,byy+19,13,0,TAU);bx.fill();
  
  bx.fillStyle=LG(bx,0,0,420,0,[[0,'rgba(170,205,225,.5)'],[1,'rgba(170,205,225,0)']]);bx.fillRect(0,0,420,MAPB);
  // ---------- foreground terrace: railing + floor
  K.promenade(cx3,GR,'#d9cfb2','#c8bd9e',3);
  cx3.fillStyle=LG(cx3,0,GR-64,0,GR-54,[[0,'#f4ecd2'],[1,'#d6caa8']]);cx3.fillRect(0,GR-64,W,10);
  cx3.fillStyle='rgba(60,45,25,.3)';cx3.fillRect(0,GR-54,W,4);
  for(let x=0;x<W;x+=34){cx3.fillStyle=LG(cx3,x,0,x+10,0,[[0,'#efe5c6'],[1,'#b9ad8a']]);cx3.beginPath();cx3.moveTo(x+3,GR-50);cx3.quadraticCurveTo(x+9,GR-30,x+3,GR-22);cx3.lineTo(x+12,GR-22);cx3.quadraticCurveTo(x+6,GR-30,x+12,GR-50);cx3.fill();cx3.fillRect(x+1,GR-22,13,22);}
  cx3.fillStyle='#e8dec0';cx3.fillRect(0,GR-8,W,8);
  ready=true;
}

function draw(c,env){
  if(!ready)return;
  const t=env.t,DT=env.DT,wd=env.st.wd;
  c.drawImage(L.sea,0,0,W,H);
  c.save();c.beginPath();c.rect(0,0,W,MAPB);c.clip();c.lineCap='round';
  const r=rnd(Math.floor(t*4)+3),sp=.6+wd/25;
  for(let i=0;i<150;i++){const x=(r()*(W+200)+t*sp*14*(.5+r()))%(W+200)-100,y=r()*MAPB,len=6+r()*16;
    c.strokeStyle=`rgba(255,255,255,${.1+r()*.22})`;c.lineWidth=1.5+r()*1.5;c.beginPath();c.moveTo(x,y);c.lineTo(x+len,y+Math.sin(t*2+i)*1.5);c.stroke();}
  c.restore();
  c.save();c.lineCap='round';c.setLineDash([14,18]);c.lineDashOffset=-t*8;c.strokeStyle='rgba(255,255,255,.5)';c.lineWidth=3;
  c.beginPath();pathPts.forEach((p,i)=>i?c.lineTo(p[0],p[1]-3):c.moveTo(p[0],p[1]-3));c.stroke();
  c.lineDashOffset=t*6;c.strokeStyle='rgba(255,255,255,.55)';c.lineWidth=2.5;c.beginPath();L.brk=L.brk||catmull(BREAK,10);L.brk.forEach((p,i)=>i?c.lineTo(p[0]-2,p[1]-14):c.moveTo(p[0]-2,p[1]-14));c.stroke();c.restore();
  for(const b of boats){b.u+=b.sp*DT*.12;const a=b.u*TAU,x=b.cx+Math.cos(a)*b.rx,y=b.cy+Math.sin(a)*b.ry,sg=Math.sign(b.sp),dx=-Math.sin(a)*sg*b.rx,dy=Math.cos(a)*sg*b.ry,ang=Math.atan2(dy,dx);
    c.save();c.translate(x,y);c.rotate(ang);c.scale(b.s,b.s);
    c.fillStyle='rgba(255,255,255,.35)';c.beginPath();c.moveTo(-8,0);c.lineTo(-60,-12);c.lineTo(-60,12);c.fill();
    c.fillStyle='rgba(10,40,80,.3)';c.beginPath();c.ellipse(3,4,22,8,0,0,TAU);c.fill();
    c.fillStyle='#c0563a';c.beginPath();c.moveTo(-18,-6);c.quadraticCurveTo(10,-10,24,0);c.quadraticCurveTo(10,10,-18,6);c.closePath();c.fill();
    c.fillStyle='#f4e8c8';c.fillRect(-6,-4,12,8);c.restore();}
  ship.x+=ship.sp*DT;if(ship.x>W+120)ship.x=-120;
  c.save();c.translate(ship.x,ship.y);c.fillStyle='rgba(255,255,255,.3)';c.beginPath();c.moveTo(-50,0);c.lineTo(-250,-18);c.lineTo(-250,18);c.fill();
  c.fillStyle='rgba(0,20,50,.3)';c.fillRect(-48,-8,112,22);c.fillStyle='#53606e';c.fillRect(-52,-12,112,22);c.fillStyle='#b9c2cc';c.fillRect(-10,-9,34,16);c.fillStyle='#b64a3a';c.fillRect(36,-9,18,16);c.restore();
  c.drawImage(L.land,0,0,W,H);
  c.fillStyle='#d9433b';c.save();c.translate(L.qx+1,L.qy+1);c.rotate(Math.sin(t*3)*.2);c.fillRect(0,-1,10,5);c.restore();
  for(const v of cars){v.s=(v.s+v.sp*DT*.1+1)%1;const tot=L.roadCum[L.roadCum.length-1],p=atLen(L.road,L.roadCum,v.s*tot);
    const o=(v.lane?-9:9);c.save();c.translate(p[0]-Math.sin(p[2])*o,p[1]+Math.cos(p[2])*o);c.rotate(p[2]+(v.sp<0?Math.PI:0));
    c.fillStyle='rgba(0,0,0,.28)';c.fillRect(-6,-2.5,13,7);c.fillStyle=v.c;rr(c,-6,-3.5,12,7,2);c.fill();c.fillStyle='rgba(20,30,40,.7)';c.fillRect(-1,-2.5,5,5);c.restore();}
  for(const tm of trams){tm.s=(tm.s+tm.dir*DT*.012+1)%1;const tot=L.trackCum[L.trackCum.length-1];
    for(let k=0;k<3;k++){const p=atLen(L.track,L.trackCum,((tm.s*tot-k*27*tm.dir)+tot)%tot);c.save();c.translate(p[0],p[1]);c.rotate(p[2]);
      c.fillStyle='rgba(0,0,0,.3)';rr(c,-12,-5,26,13,3);c.fill();c.fillStyle=tm.col;rr(c,-13,-6,26,12,3);c.fill();c.fillStyle='#f6efd0';c.fillRect(-9,-4,18,8);c.fillStyle='rgba(60,80,100,.55)';for(let w=-8;w<8;w+=5)c.fillRect(w,-3,3.4,6);c.restore();}}
  const sh=env.p*.16+env.st.rn*.06;
  if(sh>.01){c.save();c.beginPath();c.rect(0,0,W,MAPB);c.clip();for(const s of shadowsC){s.x+=s.sp*DT*(1+wd/20);if(s.x>W+s.r*1.4)s.x=-s.r*1.4;
    c.fillStyle=RG(c,s.x,s.y,s.r*.2,s.r,[[0,`rgba(20,30,50,${sh*1.3})`],[1,'rgba(20,30,50,0)']]);c.fillRect(s.x-s.r,s.y-s.r*.7,s.r*2,s.r*1.4);}c.restore();}
  c.drawImage(L.fore,0,0,W,H);
}

function lights(c,env){
  const n=env.n,t=env.t,p=env.p;c.save();c.beginPath();c.rect(0,0,W,MAPB);c.clip();c.globalAlpha=Math.min(1,n*(1-p*.3));c.globalCompositeOperation='lighter';
  c.fillStyle=LG(c,0,300,0,MAPB,[[0,'rgba(255,190,100,0)'],[1,'rgba(255,190,100,.2)']]);c.fillRect(0,300,W,MAPB-300);
  const r=rnd(42);c.save();c.clip(L.cityClip,'evenodd');c.translate(900,800);c.rotate(-.2);
  for(const b of blocksLit){if(r()<.5){c.fillStyle='rgba(255,205,120,.55)';c.fillRect(b[0]+8+r()*30,b[1]+8+r()*20,6+r()*16,5);}c.fillStyle='rgba(255,200,110,.10)';c.fillRect(b[0]+b[2],b[1]-6,12,b[3]+12);}
  c.restore();
  for(const q of lampPts)K.glow(c,q[0],q[1],22,'255,225,150',.8);
  for(const v of cars){const tot=L.roadCum[L.roadCum.length-1],q=atLen(L.road,L.roadCum,v.s*tot),o=(v.lane?-9:9),dir=q[2]+(v.sp<0?Math.PI:0);
    K.glow(c,q[0]-Math.sin(q[2])*o+Math.cos(dir)*8,q[1]+Math.cos(q[2])*o+Math.sin(dir)*8,16,'255,245,200',.8);}
  c.save();c.translate(L.qx+1,L.qy+1);c.rotate(t*.7);c.fillStyle=LG(c,0,0,420,0,[[0,'rgba(255,240,170,.55)'],[1,'rgba(255,240,170,0)']]);c.beginPath();c.moveTo(0,0);c.lineTo(420,-46);c.lineTo(420,46);c.fill();c.restore();
  K.glow(c,L.qx+1,L.qy+1,60,'255,235,150',.9);
  K.glow(c,1500,676,130,'255,225,170',.38);
  c.restore();
  c.globalAlpha=Math.min(1,n);c.globalCompositeOperation='lighter';
  for(const x of [240,820,1400,1880])K.glow(c,x,GR-30,150,'255,225,150',.35);
}

window.registerScene({id:'aerial',title:'Alexandria from above',build,draw,lights});
})();
