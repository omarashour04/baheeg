/* Bibliotheca Alexandrina, close view: tilted disc roof, carved granite wall, reflecting pool, sea plaza, planetarium. */
(function(){
'use strict';
const K=window.AlxKit,W=K.W,H=K.H,TAU=K.TAU,LG=K.LG,RG=K.RG,rr=K.rr,rnd=K.rnd;
const HOR=560,CX=1130,RX=560,PLAZA=782,POOL0=800,POOL1=896,GR=K.GROUND;
let L={},lit=[],ready=false;
const walkers=[];{const r=rnd(8);for(let i=0;i<7;i++)walkers.push({x:r()*W,sp:(8+r()*10)*(r()<.5?-1:1),h:34+r()*10,ph:r()*6,c:['#3b3f4a','#5a4a3c','#2f4a5a','#6a3f3f','#4b4b55'][i%5]});}
const ships=[{x:200,sp:2.2}];
const boatsA=[{x:330,y:690,d:1,sp:5,s:.7},{x:1700,y:640,d:-1,sp:4,s:.5}];

// tilted ellipse point (theta), centre (cx,cy), radii, tilt a
const ep=(cx,cy,rx,ry,a,th)=>[cx+rx*Math.cos(th)*Math.cos(a)-ry*Math.sin(th)*Math.sin(a),cy+rx*Math.cos(th)*Math.sin(a)+ry*Math.sin(th)*Math.cos(a)];
const RIM={cx:CX,cy:500,rx:RX,ry:92,a:.06},ROOF={cx:CX,cy:462,rx:RX+6,ry:118,a:.14};
const WALLH=262;

function build(q,env){
  const [a,ax]=K.layer(q),[b,bx]=K.layer(q);L.sea=a;L.b=b;lit=[];
  const r=rnd(77);
  // ---------- sea + far shore
  ax.fillStyle=LG(ax,0,HOR,0,PLAZA+10,[[0,'#9bd6f0'],[.2,'#5ab4e2'],[.6,'#2f88c8'],[1,'#1f6aa8']]);ax.fillRect(0,HOR,W,PLAZA+10-HOR);
  ax.fillStyle=LG(ax,0,HOR,0,HOR+30,[[0,'rgba(255,255,255,.55)'],[1,'rgba(255,255,255,0)']]);ax.fillRect(0,HOR,W,30);
  // far shoreline buildings (hazy) on the right
  for(let x=1500;x<W;x+=26+r()*30){const h=14+r()*40;ax.fillStyle=`rgba(190,205,216,${.55+r()*.2})`;ax.fillRect(x,HOR-h,22+r()*16,h+2);}
  ax.fillStyle='rgba(205,220,232,.7)';ax.fillRect(1480,HOR-3,W-1480,5);
  // ---------- building layer
  bx.fillStyle='rgba(0,0,0,0)';
  // plaza ground
  bx.fillStyle=LG(bx,0,PLAZA,0,GR,[[0,'#e9e1cc'],[1,'#d6cbb0']]);bx.fillRect(0,PLAZA,W,GR-PLAZA);
  bx.fillStyle='#b8ad90';bx.fillRect(0,PLAZA-2,W,6);
  // seaward parapet wall left of the building
  bx.fillStyle=LG(bx,0,PLAZA-30,0,PLAZA,[[0,'#cfc4a6'],[1,'#a79b7c']]);bx.fillRect(0,PLAZA-30,W,30);
  bx.fillStyle='#efe6cc';bx.fillRect(0,PLAZA-34,W,6);
  // granite wall (front half of the cylinder, below the glass band)
  const front=(E,dy)=>{const p=[];for(let i=0;i<=60;i++){const th=Math.PI*i/60,pt=ep(E.cx,E.cy,E.rx,E.ry,E.a,th);p.push([pt[0],pt[1]+(dy||0)]);}return p;};
  const rimF=front(RIM,0),roofF=front(ROOF,0);
  // wall body between rim and wall bottom
  bx.beginPath();rimF.forEach((p,i)=>i?bx.lineTo(p[0],p[1]):bx.moveTo(p[0],p[1]));
  for(let i=60;i>=0;i--){const p=rimF[i];bx.lineTo(p[0],p[1]+WALLH+(RIM.cx-p[0])*-.0);}
  bx.closePath();
  bx.fillStyle=LG(bx,CX-RX,0,CX+RX,0,[[0,'#cfc8b6'],[.22,'#b4ad9a'],[.55,'#8f8878'],[.85,'#6c675b'],[1,'#58544a']]);bx.fill();
  // carved letters (foreshortened toward the edges)
  bx.save();bx.beginPath();rimF.forEach((p,i)=>i?bx.lineTo(p[0],p[1]):bx.moveTo(p[0],p[1]));for(let i=60;i>=0;i--){const p=rimF[i];bx.lineTo(p[0],p[1]+WALLH);}bx.closePath();bx.clip();
  const rg=rnd(311);
  for(let row=0;row<8;row++){for(let i=1;i<86;i++){const th=Math.PI*i/86,pt=ep(RIM.cx,RIM.cy,RIM.rx,RIM.ry,RIM.a,th),fs=Math.sin(th);
    if(rg()<.18)continue;const gx=pt[0],gy=pt[1]+22+row*30,gw=11*fs+1.5,gh=15;
    for(const [off,col] of [[1.4,'rgba(255,255,240,.28)'],[0,'rgba(38,34,26,.55)']]){bx.strokeStyle=col;bx.lineWidth=1.8*(.4+fs*.6);bx.lineCap='round';bx.beginPath();
      const k=rg()*6|0,x0=gx-gw/2+off,y0=gy+off;
      if(k===0){bx.moveTo(x0,y0);bx.lineTo(x0+gw,y0+gh);bx.moveTo(x0+gw,y0);bx.lineTo(x0,y0+gh);}
      else if(k===1){bx.ellipse(x0+gw/2,y0+gh/2,gw/2,gh/2,0,0,TAU);}
      else if(k===2){bx.moveTo(x0,y0);bx.lineTo(x0+gw,y0);bx.lineTo(x0+gw/2,y0+gh);bx.closePath();}
      else if(k===3){bx.moveTo(x0+gw/2,y0);bx.lineTo(x0+gw/2,y0+gh);bx.moveTo(x0,y0+gh*.4);bx.lineTo(x0+gw,y0+gh*.4);}
      else if(k===4){bx.moveTo(x0,y0+gh);bx.quadraticCurveTo(x0+gw/2,y0-gh*.3,x0+gw,y0+gh);}
      else{bx.moveTo(x0,y0);bx.lineTo(x0+gw,y0+gh*.35);bx.lineTo(x0,y0+gh*.7);bx.lineTo(x0+gw,y0+gh);}
      bx.stroke();}}}
  // horizontal course joints
  bx.strokeStyle='rgba(30,26,20,.18)';bx.lineWidth=2;for(let row=0;row<9;row++){bx.beginPath();rimF.forEach((p,i)=>{const y=p[1]+8+row*30;i?bx.lineTo(p[0],y):bx.moveTo(p[0],y);});bx.stroke();}
  bx.restore();
  // base shadow
  bx.fillStyle=LG(bx,0,PLAZA-40,0,PLAZA+4,[[0,'rgba(20,16,10,0)'],[1,'rgba(20,16,10,.38)']]);
  bx.beginPath();rimF.forEach((p,i)=>i?bx.lineTo(p[0],p[1]+WALLH):bx.moveTo(p[0],p[1]+WALLH));for(let i=60;i>=0;i--)bx.lineTo(rimF[i][0],rimF[i][1]+WALLH-40);bx.closePath();bx.fill();
  // glass band between roof front edge and rim (the exposed glass wall at the high end)
  bx.beginPath();roofF.forEach((p,i)=>i?bx.lineTo(p[0],p[1]):bx.moveTo(p[0],p[1]));for(let i=60;i>=0;i--)bx.lineTo(rimF[i][0],rimF[i][1]);bx.closePath();
  bx.fillStyle=LG(bx,0,330,0,540,[[0,'#cfe6f0'],[1,'#6f9fb8']]);bx.fill();
  bx.save();bx.clip();bx.strokeStyle='rgba(255,255,255,.45)';bx.lineWidth=2;for(let x=CX-RX;x<CX+RX;x+=14){bx.beginPath();bx.moveTo(x,300);bx.lineTo(x,560);bx.stroke();}
  for(let i=0;i<5;i++){const win=[CX-RX+40+i*200+(i*37%60),0];}
  bx.restore();
  // glass band lit windows (night)
  for(let x=CX-RX+30;x<CX+RX*.5;x+=22){const th=Math.acos((x-CX)/RX);const p0=ep(ROOF.cx,ROOF.cy,ROOF.rx,ROOF.ry,ROOF.a,th),p1=ep(RIM.cx,RIM.cy,RIM.rx,RIM.ry,RIM.a,th);if(p1[1]-p0[1]>14)lit.push([x,p0[1]+4,14,p1[1]-p0[1]-8,r()]);}
  // roof disc
  bx.beginPath();for(let i=0;i<=90;i++){const pt=ep(ROOF.cx,ROOF.cy,ROOF.rx,ROOF.ry,ROOF.a,TAU*i/90);i?bx.lineTo(pt[0],pt[1]):bx.moveTo(pt[0],pt[1]);}bx.closePath();
  bx.fillStyle=LG(bx,CX-RX,330,CX+RX,560,[[0,'#f2f5f7'],[.5,'#c6ced6'],[1,'#8f9aa6']]);bx.fill();
  bx.strokeStyle='rgba(70,80,92,.65)';bx.lineWidth=4;bx.stroke();
  bx.save();bx.clip();
  // skylight glass in the back-left of the roof and aluminium panels
  bx.fillStyle=LG(bx,0,330,0,480,[[0,'rgba(120,175,205,.75)'],[1,'rgba(170,205,225,.25)']]);
  bx.beginPath();bx.ellipse(CX-70,ROOF.cy-24,RX*.8,ROOF.ry*.56,.1,Math.PI,TAU);bx.fill();
  bx.strokeStyle='rgba(60,75,90,.35)';bx.lineWidth=1.6;
  for(let k=-14;k<=14;k++){bx.beginPath();const a0=k/14*Math.PI*.9;const p0=ep(ROOF.cx,ROOF.cy,ROOF.rx*.05,ROOF.ry*.05,ROOF.a,a0),p1=ep(ROOF.cx,ROOF.cy,ROOF.rx,ROOF.ry,ROOF.a,Math.PI/2+a0*1.0);bx.moveTo(CX+k*8,ROOF.cy-ROOF.ry);bx.lineTo(CX+k*50,ROOF.cy+ROOF.ry+30);bx.stroke();}
  for(let s=.2;s<1;s+=.2){bx.beginPath();for(let i=0;i<=60;i++){const pt=ep(ROOF.cx,ROOF.cy,ROOF.rx*s,ROOF.ry*s,ROOF.a,TAU*i/60);i?bx.lineTo(pt[0],pt[1]):bx.moveTo(pt[0],pt[1]);}bx.stroke();}
  bx.fillStyle=LG(bx,0,ROOF.cy,0,ROOF.cy+ROOF.ry,[[0,'rgba(0,0,0,0)'],[1,'rgba(40,50,70,.28)']]);bx.fillRect(0,ROOF.cy,W,ROOF.ry+30);
  bx.restore();
  // tall slender lamp/mast tops: the entrance bridge pillars
  bx.fillStyle='#8f8878';rr(bx,CX-30,PLAZA-96,60,96,4);bx.fill();bx.fillStyle='#1c1812';rr(bx,CX-20,PLAZA-76,40,76,3);bx.fill();
  bx.fillStyle='rgba(120,170,200,.35)';bx.fillRect(CX-20,PLAZA-76,40,40);
  // planetarium sphere on a platform
  const sx=690,sy=PLAZA-6,sr=86;
  bx.fillStyle=LG(bx,0,sy-8,0,sy+14,[[0,'#bdb39a'],[1,'#8f866f']]);bx.beginPath();bx.ellipse(sx,sy+2,150,22,0,0,TAU);bx.fill();
  bx.fillStyle='#e4dcc6';bx.beginPath();bx.ellipse(sx,sy-2,140,16,0,0,TAU);bx.fill();
  bx.fillStyle=RG(bx,sx-28,sy-sr-24,6,sr+26,[[0,'#f4f7f9'],[.5,'#aeb8c2'],[1,'#586270']]);bx.beginPath();bx.arc(sx,sy-sr+4,sr,0,TAU);bx.fill();
  bx.strokeStyle='rgba(60,72,86,.45)';bx.lineWidth=2;for(let i=-3;i<=3;i++){bx.beginPath();bx.ellipse(sx,sy-sr+4,sr*Math.abs(Math.cos(i*.4)),sr,0,Math.PI*.5,Math.PI*1.5);bx.stroke();}
  for(let i=1;i<6;i++){bx.beginPath();bx.ellipse(sx,sy-sr+4+(i-3)*22,Math.sqrt(Math.max(0,sr*sr-((i-3)*22)**2)),7,0,0,TAU);bx.stroke();}
  bx.fillStyle='#585f6c';bx.fillRect(sx-30,sy-18,60,18);
  // pool
  bx.fillStyle='#bfb59a';bx.fillRect(0,POOL0-8,W,POOL1-POOL0+16);
  bx.save();bx.beginPath();bx.rect(0,POOL0,W,POOL1-POOL0);bx.clip();
  bx.fillStyle=LG(bx,0,POOL0,0,POOL1,[[0,'#3d7fa8'],[1,'#68a9cc']]);bx.fillRect(0,POOL0,W,POOL1-POOL0);
  // reflection of the wall + roof (flip around the wall base)
  bx.globalAlpha=.4;bx.save();bx.translate(0,2*PLAZA+8);bx.scale(1,-1);bx.drawImage(b,0,0,W,H,0,0,W,H);bx.restore();bx.globalAlpha=1;
  bx.fillStyle=LG(bx,0,POOL0,0,POOL1,[[0,'rgba(40,100,150,.25)'],[1,'rgba(70,140,190,.55)']]);bx.fillRect(0,POOL0,W,POOL1-POOL0);
  bx.restore();
  bx.fillStyle='#efe6cc';bx.fillRect(0,POOL1,W,6);bx.fillStyle='rgba(60,45,25,.3)';bx.fillRect(0,POOL1+6,W,3);
  // front promenade (shared strip)
  K.promenade(bx,GR,'#dcd3b8','#cdc2a4',9);
  // lamps
  L.lamps=[];for(const lx of [470,1250,1780])L.lamps.push(K.lamp(bx,lx,GR,792,lx<1000?1:-1));
  ready=true;
}

function draw(c,env){
  if(!ready)return;
  const t=env.t,wd=env.st.wd;
  c.drawImage(L.sea,0,0,W,H);
  K.waves(c,t,env,HOR+12,PLAZA-30,{lines:12,amp:.9});
  // ships on the horizon + sailboats
  for(const s of ships){s.x+=s.sp*env.DT;if(s.x>W+80)s.x=-80;c.fillStyle='#6d7a88';c.fillRect(s.x-34,HOR-12,68,10);c.fillRect(s.x-6,HOR-24,22,12);c.fillStyle='#b64a3a';c.fillRect(s.x+4,HOR-30,6,6);}
  for(const b of boatsA){b.x+=b.d*b.sp*env.DT*3;if(b.x>W+120)b.x=-120;if(b.x<-120)b.x=W+120;K.boat(c,b.x,b.y,b.d,b.s,t,'#c0563a');}
  c.drawImage(L.b,0,0,W,H);
  // pool ripples + reflection shimmer
  c.save();c.beginPath();c.rect(0,POOL0,W,POOL1-POOL0);c.clip();
  const amp=1+wd/20;
  for(let k=0;k<9;k++){const y=POOL0+6+k*10.5;c.beginPath();for(let x=0;x<=W;x+=30){const yy=y+Math.sin(x*.03+t*(1.2+k*.1)+k)*1.3*amp;x?c.lineTo(x,yy):c.moveTo(x,yy);}
    c.strokeStyle=`rgba(255,255,255,${.12+.02*k})`;c.lineWidth=1.8;c.stroke();
    c.beginPath();for(let x=0;x<=W;x+=30){const yy=y+4+Math.sin(x*.025-t*(1+k*.08)+k*2)*1.2*amp;x?c.lineTo(x,yy):c.moveTo(x,yy);}
    c.strokeStyle='rgba(15,60,110,.12)';c.stroke();}
  c.restore();
  // people strolling along the pool edge
  for(const w of walkers){w.x+=w.sp*env.DT;if(w.x>W+30)w.x=-30;if(w.x<-30)w.x=W+30;K.person(c,w.x,POOL1-2+((w.ph*7)%1)*10,w.h,t,w.ph,w.c,w.sp>0?1:-1);}
  // palms
  K.palm(c,1870,GR+4,300,-50,t,wd,9);K.palm(c,1590,POOL0,170,20,t,wd,5,.75);K.palm(c,410,POOL0,160,-20,t,wd,3,.7);
}

function lights(c,env){
  const n=env.n,t=env.t,p=env.p;c.globalAlpha=Math.min(1,n*(1-p*.3));
  K.litWindows(c,lit,n,'#ffe6a0');
  c.globalCompositeOperation='lighter';
  // uplights on the carved wall
  for(let x=CX-RX+60;x<CX+RX-40;x+=95){c.save();c.translate(x,PLAZA-10);c.scale(.55,1.5);K.glow(c,0,-40,110,'255,214,140',.38);c.restore();}
  // roof skylight glow
  K.glow(c,CX-90,ROOF.cy-30,420,'255,235,170',.28);
  K.glow(c,CX,PLAZA-40,150,'255,225,150',.5);
  K.glow(c,690,PLAZA-80,170,'200,220,255',.35);
  for(const l of L.lamps){K.glow(c,l[0],l[1],200,'255,225,140',.7);
    c.save();c.translate(l[0],POOL0+40);c.scale(1,.18);K.glow(c,0,0,160,'255,225,150',.9);c.restore();}
  // reflections in the pool
  c.fillStyle=LG(c,0,POOL0,0,POOL1,[[0,'rgba(255,214,140,.25)'],[1,'rgba(255,214,140,0)']]);c.fillRect(CX-RX*.9,POOL0,RX*1.8,POOL1-POOL0);
  for(let i=0;i<14;i++){const x=CX-RX*.8+i*(RX*1.6/13)+Math.sin(t*1.5+i)*4;c.fillStyle='rgba(255,230,170,.18)';c.fillRect(x,POOL0+4+((i*13)%60),26,2);}
}

window.registerScene({id:'biblio',title:'Bibliotheca Alexandrina',build,draw,lights});
})();
