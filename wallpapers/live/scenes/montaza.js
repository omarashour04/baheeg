/* Montaza Palace and gardens: the Haramlek palace with its tower on a bluff above the sea,
   terraced lawns, flower beds, cypresses, palms and a working fountain. */
(function(){
'use strict';
const K=window.AlxKit,W=K.W,H=K.H,TAU=K.TAU,LG=K.LG,RG=K.RG,rr=K.rr,rnd=K.rnd,GR=K.GROUND;
const HOR=500,PB=668;                 // horizon, palace base line
const FOUN={x:1250,y:826};
let L={},lit=[],lampsP=[],ready=false;
const walkers=[];{const r=rnd(5);for(let i=0;i<5;i++)walkers.push({x:r()*W,sp:(8+r()*9)*(r()<.5?-1:1),h:36+r()*8,ph:r()*6,c:['#3b3f4a','#5a4a3c','#2f4a5a','#6a3f3f','#4b4b55'][i%5]});}
const drops=[];{const r=rnd(7);for(let i=0;i<70;i++)drops.push({a:r()*6.28,v:.7+r()*.5,ph:r()});}
const boat={x:200,sp:5};

function arch(x,cx,y,w,h,fill,rim){x.fillStyle=fill;x.beginPath();x.moveTo(cx-w/2,y+h);x.lineTo(cx-w/2,y+w/2);x.arc(cx,y+w/2,w/2,Math.PI,0);x.lineTo(cx+w/2,y+h);x.fill();if(rim){x.strokeStyle=rim;x.lineWidth=2.5;x.beginPath();x.arc(cx,y+w/2,w/2+3,Math.PI,0);x.stroke();}}

function build(q,env){
  const [a,ax]=K.layer(q),[b,bx]=K.layer(q),[c3,cx]=K.layer(q);L.sea=a;L.pal=b;L.garden=c3;const r=rnd(21);lit=[];lampsP=[];
  // ---------- sea and bluff
  ax.fillStyle=LG(ax,0,HOR,0,720,[[0,'#9bd6f0'],[.2,'#5ab4e2'],[.7,'#2f88c8'],[1,'#1f6aa8']]);ax.fillRect(0,HOR,W,720-HOR);
  ax.fillStyle=LG(ax,0,HOR,0,HOR+30,[[0,'rgba(255,255,255,.55)'],[1,'rgba(255,255,255,0)']]);ax.fillRect(0,HOR,W,30);
  // headland on the left horizon
  ax.fillStyle='rgba(190,205,216,.6)';ax.beginPath();ax.moveTo(0,HOR);ax.quadraticCurveTo(160,HOR-24,330,HOR);ax.fill();
  // ---------- palace layer: bluff + palace
  // cliff/bluff
  bx.fillStyle=LG(bx,0,PB-20,0,PB+60,[[0,'#8f8a6a'],[1,'#6f6a50']]);
  bx.beginPath();bx.moveTo(560,PB+40);bx.quadraticCurveTo(700,PB-6,860,PB-14);bx.lineTo(W,PB-14);bx.lineTo(W,PB+120);bx.lineTo(560,PB+120);bx.closePath();bx.fill();
  for(let i=0;i<60;i++){bx.fillStyle=r()<.5?'rgba(255,240,200,.14)':'rgba(40,30,15,.18)';bx.beginPath();bx.ellipse(700+r()*1220,PB+r()*100,6+r()*18,3+r()*7,r(),0,TAU);bx.fill();}
  // pines/green on the bluff top
  for(let x=640;x<860;x+=26){const hh=40+r()*50;bx.fillStyle='#2f6a3c';bx.beginPath();bx.moveTo(x,PB+10);bx.lineTo(x+13,PB-hh);bx.lineTo(x+26,PB+10);bx.fill();}
  // palace body: three storeys
  const px=860,pw=780,top=PB-262;
  const wall=LG(bx,0,top,0,PB,[[0,'#f0dfa8'],[1,'#e3cc8c']]);
  bx.fillStyle='rgba(50,40,20,.22)';bx.fillRect(px+10,top+14,pw,262);
  bx.fillStyle=wall;bx.fillRect(px,top,pw,262);
  // roof parapet + red tile band
  bx.fillStyle='#c9b274';bx.fillRect(px-8,top-14,pw+16,14);bx.fillStyle='#b5503a';bx.fillRect(px-8,top-26,pw+16,12);
  for(let x=px-8;x<px+pw+8;x+=10){bx.fillStyle='rgba(60,20,10,.25)';bx.fillRect(x,top-26,1.5,12);}
  // floor lines
  bx.fillStyle='rgba(120,95,40,.35)';bx.fillRect(px,top+94,pw,4);bx.fillRect(px,top+180,pw,4);
  // arcade on ground floor + arched windows upper floors (central bay is wider)
  for(let i=0;i<14;i++){const cxx=px+34+i*55.5;if(cxx>1160&&cxx<1340)continue;
    arch(bx,cxx,top+196,34,60,'#5a4630','#d2bd82');}
  for(let i=0;i<14;i++){const cxx=px+34+i*55.5;if(cxx>1160&&cxx<1340)continue;
    arch(bx,cxx,top+108,26,58,'#4b6a74','#d2bd82');bx.fillStyle='rgba(255,255,255,.25)';bx.fillRect(cxx-10,top+124,6,36);bx.fillStyle='#8a6a3a';bx.fillRect(cxx-16,top+160,32,5);
    lit.push([cxx-13,top+128,26,34,r()]);
    arch(bx,cxx,top+22,22,52,'#4b6a74','#d2bd82');lit.push([cxx-11,top+34,22,38,r()]);}
  // central porch with tall arches
  bx.fillStyle='#f6ead0';bx.fillRect(1156,top-6,188,268);bx.fillStyle='rgba(120,95,40,.25)';bx.fillRect(1156,top-6,6,268);
  for(let i=0;i<3;i++){arch(bx,1188+i*62,top+196,44,68,'#3d2f22','#c9b274');}
  for(let i=0;i<3;i++){arch(bx,1188+i*62,top+98,40,70,'#4b6a74','#c9b274');lit.push([1188+i*62-17,top+120,34,52,r()]);}
  bx.fillStyle='#b5503a';bx.beginPath();bx.moveTo(1148,top-6);bx.lineTo(1250,top-58);bx.lineTo(1352,top-6);bx.fill();
  bx.fillStyle='#e8d6a0';bx.beginPath();bx.moveTo(1170,top-6);bx.lineTo(1250,top-44);bx.lineTo(1330,top-6);bx.fill();
  // wing domes
  for(const dx of [900,1600]){bx.fillStyle='#e8d6a0';bx.fillRect(dx-34,top-60,68,34);bx.fillStyle=LG(bx,dx-34,0,dx+34,0,[[0,'#6fb0a2'],[1,'#3d7f74']]);bx.beginPath();bx.arc(dx,top-60,36,Math.PI,0);bx.fill();bx.fillStyle='#d9c88a';bx.fillRect(dx-1.5,top-110,3,16);}
  // the tower (Florentine style) on the right of the palace
  const tx=1440,tw=96,tt=top-175;
  bx.fillStyle='rgba(50,40,20,.22)';bx.fillRect(tx+8,tt+10,tw,PB-tt-10);
  bx.fillStyle=LG(bx,tx,0,tx+tw,0,[[0,'#f2e2ae'],[.7,'#e2cc8c'],[1,'#b8a366']]);bx.fillRect(tx,tt,tw,PB-tt);
  bx.fillStyle='rgba(120,95,40,.3)';for(let yy=tt+60;yy<PB-20;yy+=64)bx.fillRect(tx,yy,tw,3);
  for(let yy=tt+86;yy<PB-90;yy+=64){arch(bx,tx+tw/2,yy,18,34,'#4b6a74','#c9b274');lit.push([tx+tw/2-8,yy+10,16,24,r()]);}
  // belvedere
  bx.fillStyle='#d2bd82';bx.fillRect(tx-10,tt-6,tw+20,12);
  bx.fillStyle='#f4e8c2';bx.fillRect(tx-4,tt-52,tw+8,48);
  for(let i=0;i<4;i++){arch(bx,tx+8+i*27,tt-48,20,44,'#3d2f22',null);lit.push([tx-2+i*27,tt-40,20,34,.1+i*.1]);}
  bx.fillStyle='#d2bd82';bx.fillRect(tx-10,tt-58,tw+20,10);
  bx.fillStyle=LG(bx,tx-10,0,tx+tw+10,0,[[0,'#d4623f'],[1,'#8f3a28']]);bx.beginPath();bx.moveTo(tx-12,tt-58);bx.lineTo(tx+tw/2,tt-150);bx.lineTo(tx+tw+12,tt-58);bx.fill();
  bx.fillStyle='#e8c860';bx.fillRect(tx+tw/2-1.5,tt-178,3,32);bx.beginPath();bx.arc(tx+tw/2,tt-150,5,0,TAU);bx.fill();
  L.flag=[tx+tw/2+1,tt-178];
  // ---------- gardens: terraces, hedges, beds, stairs, trees
  cx.fillStyle=LG(cx,0,PB+8,0,GR,[[0,'#5fa24a'],[.5,'#4f9140'],[1,'#3f8338']]);cx.fillRect(0,PB+8,W,GR-PB-8);
  // terrace retaining walls
  for(const [y,hh] of [[724,18],[792,20],[868,24]]){cx.fillStyle=LG(cx,0,y,0,y+hh,[[0,'#eadcb0'],[1,'#b8a674']]);cx.fillRect(0,y,W,hh);cx.fillStyle='rgba(60,45,25,.3)';cx.fillRect(0,y+hh,W,3);
    cx.fillStyle='rgba(255,255,255,.35)';cx.fillRect(0,y,W,3);}
  // mowing stripes
  for(let i=0;i<40;i++){cx.fillStyle=i%2?'rgba(255,255,255,.04)':'rgba(0,40,0,.05)';cx.fillRect(i*50,PB+8,50,GR-PB-8);}
  // flower beds on each terrace
  const bed=['#e5533d','#f2c14e','#e873a8','#f5f1e0','#b06ad8'];
  for(const y of [702,768,838]){for(let x=0;x<W;x+=14){if(x>1170&&x<1330)continue;const col=bed[(x/14|0)%bed.length];cx.fillStyle='#2f6a38';cx.fillRect(x,y-4,14,10);cx.fillStyle=col;cx.beginPath();cx.arc(x+7,y,4.4,0,TAU);cx.fill();}}
  // central staircase and pool path
  cx.fillStyle='#e9dfc2';cx.beginPath();cx.moveTo(1190,PB+8);cx.lineTo(1310,PB+8);cx.lineTo(1340,GR);cx.lineTo(1160,GR);cx.fill();
  cx.strokeStyle='rgba(100,80,40,.35)';cx.lineWidth=2;for(let y=PB+20;y<GR;y+=16){const f=(y-PB)/(GR-PB);cx.beginPath();cx.moveTo(1190-30*f,y);cx.lineTo(1310+30*f,y);cx.stroke();}
  // fountain basin
  cx.fillStyle='#efe6cc';cx.beginPath();cx.ellipse(FOUN.x,FOUN.y+8,132,34,0,0,TAU);cx.fill();
  cx.fillStyle='#bdb292';cx.beginPath();cx.ellipse(FOUN.x,FOUN.y+10,120,28,0,0,TAU);cx.fill();
  cx.fillStyle=LG(cx,0,FOUN.y-10,0,FOUN.y+36,[[0,'#5fb2d6'],[1,'#3d8fbb']]);cx.beginPath();cx.ellipse(FOUN.x,FOUN.y+8,112,24,0,0,TAU);cx.fill();
  cx.fillStyle='#d9ceae';rr(cx,FOUN.x-10,FOUN.y-30,20,36,4);cx.fill();cx.beginPath();cx.ellipse(FOUN.x,FOUN.y-30,24,6,0,0,TAU);cx.fill();
  // cypress trees and palms
  for(const [x,hh] of [[780,150],[1100,160],[1400,150],[1700,170],[560,120],[460,96],[1560,140]]){
    cx.fillStyle='rgba(20,40,20,.3)';cx.beginPath();cx.ellipse(x+14,PB+hh*.2+30,18,6,0,0,TAU);cx.fill();}
  // lawn-level stone path (walkable strip)
  K.promenade(cx,GR,'#e0d6b8','#cfc4a4',6);
  cx.fillStyle='#efe5c6';cx.fillRect(0,GR-12,W,8);
  // balustrade posts along the lawn edge
  for(let x=0;x<W;x+=44){cx.fillStyle='#e8dec0';cx.fillRect(x+4,GR-32,10,20);cx.fillStyle='#d2c7a4';cx.fillRect(x+2,GR-34,14,4);}
  cx.fillStyle='#efe5c6';cx.fillRect(0,GR-40,W,6);
  // lamps
  for(const lx of [300,900,1620])lampsP.push(K.lamp(cx,lx,GR,782,lx<1000?1:-1));
  ready=true;
}
const CYP=[[780,150],[1100,160],[1400,150],[1700,170],[560,120],[460,96],[1560,140]];
function cypress(c,x,base,h,t,wd,ph){const sw=Math.sin(t*1.2+ph)*(1.2+wd/14);
  c.fillStyle='#1f5a30';c.beginPath();c.moveTo(x-16,base);c.quadraticCurveTo(x-20+sw*.4,base-h*.5,x+sw,base-h);c.quadraticCurveTo(x+20+sw*.4,base-h*.5,x+16,base);c.fill();
  c.fillStyle='#2f7a40';c.beginPath();c.moveTo(x-6,base);c.quadraticCurveTo(x-10+sw*.4,base-h*.5,x+sw,base-h+10);c.quadraticCurveTo(x+6+sw*.4,base-h*.5,x+4,base);c.fill();}

function draw(c,env){
  if(!ready)return;
  const t=env.t,DT=env.DT,wd=env.st.wd;
  c.drawImage(L.sea,0,0,W,H);
  K.waves(c,t,env,HOR+14,PB+30,{lines:12,amp:.9,x1:900});
  boat.x+=boat.sp*DT*3;if(boat.x>900)boat.x=-120;K.boat(c,boat.x,600,1,.8,t,'#c0563a');
  c.drawImage(L.pal,0,0,W,H);
  // flag
  const f=L.flag;c.fillStyle='#d9433b';c.beginPath();c.moveTo(f[0],f[1]);for(let i=0;i<=30;i+=5)c.lineTo(f[0]+i*1.6,f[1]+Math.sin(t*4+i*.3)*3);for(let i=30;i>=0;i-=5)c.lineTo(f[0]+i*1.6,f[1]+18+Math.sin(t*4+i*.3)*3);c.fill();
  c.strokeStyle='#3c3f4a';c.lineWidth=2.5;c.beginPath();c.moveTo(f[0],f[1]-4);c.lineTo(f[0],f[1]+30);c.stroke();
  c.drawImage(L.garden,0,0,W,H);
  CYP.forEach((p,i)=>cypress(c,p[0]+14,PB+p[1]*.2+30,p[1],t,wd,i));
  // fountain jets
  const FX=FOUN.x,FY=FOUN.y;
  c.fillStyle='rgba(235,248,255,.9)';
  for(const d of drops){const u=((t*d.v*.55+d.ph)%1),sp=d.a-3.14*.5,h=130*(1-Math.pow(2*u-1,2)),sx=Math.cos(d.a)*(.35+.65*d.ph)*70*u,sy=-(h*(.55+.45*d.ph))-30;
    c.globalAlpha=.85*(1-u*.5);c.beginPath();c.arc(FX+sx+Math.sin(t*3+d.a)*wd*.05*u,FY+sy+30*0+((d.ph)*0),2.2,0,TAU);c.fill();}
  c.globalAlpha=1;
  c.strokeStyle='rgba(235,248,255,.7)';c.lineWidth=3;c.beginPath();c.moveTo(FX,FY-30);c.quadraticCurveTo(FX+Math.sin(t*2)*3,FY-70,FX,FY-110-Math.sin(t*5)*3);c.stroke();
  c.strokeStyle='rgba(255,255,255,.5)';c.lineWidth=1.6;for(let k=0;k<4;k++){const rr_=((t*.5+k*.25)%1);c.beginPath();c.ellipse(FX,FY+8,20+rr_*88,5+rr_*18,0,0,TAU);c.globalAlpha=.6*(1-rr_);c.stroke();}c.globalAlpha=1;
  // strollers on the stone path
  for(const w of walkers){w.x+=w.sp*DT;if(w.x>W+30)w.x=-30;if(w.x<-30)w.x=W+30;K.person(c,w.x,GR+14+((w.ph*5)%1)*24,w.h,t,w.ph,w.c,w.sp>0?1:-1);}
  K.palm(c,1850,GR-10,300,-50,t,wd,9);K.palm(c,740,PB+36,160,22,t,wd,5,.55);K.palm(c,640,PB+34,170,-16,t,wd,3,.62);
}

function lights(c,env){
  const n=env.n,t=env.t,p=env.p;c.globalAlpha=Math.min(1,n*(1-p*.3));
  c.fillStyle='#ffd878';for(const w of lit)if(w[4]<.55)c.fillRect(w[0],w[1],w[2],w[3]);
  c.globalCompositeOperation='lighter';
  // facade wash + tower floodlight
  c.fillStyle=LG(c,0,PB-300,0,PB,[[0,'rgba(255,215,140,0)'],[1,'rgba(255,215,140,.28)']]);c.fillRect(860,PB-300,780,300);
  K.glow(c,1488,PB-380,260,'255,225,160',.35);
  K.glow(c,L.flag[0],L.flag[1]+70,40,'255,235,170',.5);
  // fountain colour light
  const hue=(Math.sin(t*.4)+1)/2,col=`${(80+hue*150)|0},${(170+hue*50)|0},255`;
  K.glow(c,FOUN.x,FOUN.y+4,190,col,.5);
  // garden lamps
  for(const l of lampsP){K.glow(c,l[0],l[1],200,'255,225,140',.7);c.save();c.translate(l[0],GR+36);c.scale(1,.28);K.glow(c,0,0,170,'255,225,150',.5);c.restore();}
  for(let x=60;x<W;x+=120)K.glow(c,x,GR-34,28,'255,230,170',.5);
}

window.registerScene({id:'montaza',title:'Montaza Palace and gardens',build,draw,lights});
})();
