/* Stanley Bridge, Alexandria, seen from a high terrace (slightly elevated, as in the reference photo).
   A flat multi-lane road deck on rectangular concrete piers, sand-coloured balustrade with square posts, double lamp posts,
   red-and-white kerbs, four slender towers (two at each end) with pointed arches, open belvedere and terracotta pitched roofs.
   Turquoise bay, navy open sea, breakwater rocks, sandy cove with a wooden pier and a curved cabana building, cream apartment blocks. */
(function(){
'use strict';
const K=window.AlxKit,W=K.W,H=K.H,TAU=K.TAU,LG=K.LG,RG=K.RG,rr=K.rr,rnd=K.rnd,GR=K.GROUND;
const HOR=318,MAPB=872;
const F=[640,430],N=[1700,820],CR=[250,30];       // far / near centre of the deck, cross vector at scale 1
const S=u=>.22+.78*u;
const P=(u,v,h)=>{const s=S(u);return [F[0]+(N[0]-F[0])*u+CR[0]*s*v,F[1]+(N[1]-F[1])*u+CR[1]*s*v-(h||0)*s];};
const ANG=Math.atan2(N[1]-F[1],N[0]-F[0]),TH=34,PIER=190,UMAX=1.22;
const uAt=(j,n,pw)=>Math.pow(j/n,pw||1.6)*UMAX-.02;
let L={},lit=[],lampPts=[],tops=[],footings=[],ready=false;
const cars=[];{const r=rnd(14);const cl=['#c0392b','#e8e8ec','#2e4f8f','#f2c14e','#222831','#d9d9de','#3c8f5a','#e07a2e'];
  for(let i=0;i<26;i++){const dir=i%2?1:-1,lane=[.2,.5,.8][i%3];cars.push({u:r()*1.2-.05,v:dir*lane*-1,dir,sp:(.05+r()*.03),c:cl[r()*8|0],bus:r()<.1});}}

function ptarch(x,cx,y,w,h,fill,rim){x.fillStyle=fill;x.beginPath();x.moveTo(cx-w/2,y+h);x.lineTo(cx-w/2,y+h*.45);x.quadraticCurveTo(cx-w/2,y+h*.12,cx,y);x.quadraticCurveTo(cx+w/2,y+h*.12,cx+w/2,y+h*.45);x.lineTo(cx+w/2,y+h);x.fill();
  if(rim){x.strokeStyle=rim;x.lineWidth=Math.max(1.5,w*.1);x.beginPath();x.moveTo(cx-w/2,y+h*.45);x.quadraticCurveTo(cx-w/2,y+h*.12,cx,y);x.quadraticCurveTo(cx+w/2,y+h*.12,cx+w/2,y+h*.45);x.stroke();}}

/* one tower, SQUARE in plan (front face + shaded side face), chunky stone shaft on a wide square base.
   (bx,by) = point at deck level; s = depth scale. Includes the stone base block down to the water. */
const TS=1.3;
function tower(x,bx,by,s){
  const sc=s*TS;
  const face=(l,t,w,h,d,front,side,topc)=>{      // box: front rect + right side parallelogram (+ optional top)
    x.fillStyle=front;x.fillRect(l,t,w,h);
    x.fillStyle=side;x.beginPath();x.moveTo(l+w,t);x.lineTo(l+w+d,t-d*.34);x.lineTo(l+w+d,t+h-d*.34);x.lineTo(l+w,t+h);x.closePath();x.fill();
    if(topc){x.fillStyle=topc;x.beginPath();x.moveTo(l,t);x.lineTo(l+d,t-d*.34);x.lineTo(l+w+d,t-d*.34);x.lineTo(l+w,t);x.closePath();x.fill();}};
  const stoneRows=(l,t,w,h,d,gap)=>{x.fillStyle='rgba(50,36,16,.22)';for(let yy=t+gap;yy<t+h;yy+=gap){x.fillRect(l,yy,w,1.6*sc);x.beginPath();x.moveTo(l+w,yy);x.lineTo(l+w+d,yy-d*.34);x.lineTo(l+w+d,yy-d*.34+1.6*sc);x.lineTo(l+w,yy+1.6*sc);x.fill();}};
  // ---- stone base block down to the water
  const BW=190*sc,BD=76*sc,bh=(TH+PIER)*s,bl=bx-BW/2;
  face(bl,by,BW,bh,BD,LG(x,bl,0,bl+BW,0,[[0,'#dbc088'],[1,'#b99b60']]),'#8f774a',null);
  stoneRows(bl,by,BW,bh,BD,17*sc);
  x.fillStyle='#c7ab70';x.fillRect(bl-6*sc,by+bh-24*sc,BW+12*sc,24*sc);x.fillStyle='rgba(50,36,16,.3)';x.fillRect(bl-6*sc,by+bh-4*sc,BW+12*sc,4*sc);
  // ledge with crenellations at deck level
  face(bl-6*sc,by-14*sc,BW+12*sc,16*sc,BD+6*sc,'#dcc58f','#a98c55','#ecd9a6');
  x.fillStyle='#dcc58f';for(let i=0;i<9;i++)x.fillRect(bl-6*sc+i*(BW+12*sc)/9,by-26*sc,(BW+12*sc)/9-7*sc,12*sc);
  // ---- shaft
  const SW=118*sc,SD=SW*.46,SH=270*sc,sl=bx-SW/2,st=by-14*sc-SH;
  face(sl,st,SW,SH,SD,LG(x,sl,0,sl+SW,0,[[0,'#e6cd94'],[.7,'#d1b073'],[1,'#b8985a']]),'#9a7d46',null);
  stoneRows(sl,st,SW,SH,SD,16*sc);
  x.fillStyle='rgba(255,255,255,.18)';x.fillRect(sl,st,5*sc,SH);
  // pointed arches through the base of the shaft (front and side) and arched windows above
  ptarch(x,bx-27*sc,by-14*sc-122*sc,40*sc,122*sc,'#46341d','#ecd9a2');ptarch(x,bx+27*sc,by-14*sc-122*sc,40*sc,122*sc,'#46341d','#ecd9a2');
  ptarch(x,bx-27*sc,by-14*sc-232*sc,26*sc,64*sc,'#506b73','#ecd9a2');ptarch(x,bx+27*sc,by-14*sc-232*sc,26*sc,64*sc,'#506b73','#ecd9a2');
  x.save();x.translate(sl+SW,0);x.transform(1,-.34,0,1,0,0);const sx=SD*.3;ptarch(x,SD*.5,by-14*sc-122*sc+(SD*.5)*.34,26*sc,110*sc,'#2f2212',null);x.restore();
  tops.push([bx-27*sc-13*sc,by-14*sc-224*sc,26*sc,56*sc],[bx+27*sc-13*sc,by-14*sc-224*sc,26*sc,56*sc]);
  // balcony slab
  const bt0=st-2*sc;
  face(sl-14*sc,bt0-16*sc,SW+28*sc,16*sc,SD+14*sc,'#dcc58f','#a68a52','#ecd9a6');
  x.fillStyle='#b4975a';for(let i=0;i<7;i++)x.fillRect(sl-10*sc+i*(SW+20*sc)/7,bt0,8*sc,10*sc);
  // ---- square belvedere with columns
  const VW=SW+4*sc,VH=96*sc,vl=bx-VW/2,vt=bt0-16*sc-VH,vd=VW*.46;
  x.fillStyle='rgba(28,20,8,.8)';x.fillRect(vl,vt,VW,VH);
  x.fillStyle='rgba(28,20,8,.6)';x.beginPath();x.moveTo(vl+VW,vt);x.lineTo(vl+VW+vd,vt-vd*.34);x.lineTo(vl+VW+vd,vt+VH-vd*.34);x.lineTo(vl+VW,vt+VH);x.fill();
  tops.push([vl+8*sc,vt+8*sc,VW-16*sc,VH-12*sc]);
  for(let i=0;i<6;i++){const cx=vl+i*(VW-9*sc)/5;x.fillStyle=LG(x,cx,0,cx+9*sc,0,[[0,'#f4e5b4'],[1,'#b79a60']]);x.fillRect(cx,vt,9*sc,VH);}
  for(let i=1;i<3;i++){const px=vl+VW+vd*(i/3),py=vt-vd*(i/3)*.34;x.fillStyle='#c3a56a';x.fillRect(px-3*sc,py,6*sc,VH);}
  x.fillStyle='#e8d6a0';x.fillRect(vl-2*sc,vt+VH*.58,VW+4*sc,5*sc);
  // ---- square pyramidal terracotta roof with spire
  const ov=20*sc,rl=vl-ov,rw=VW+ov*2,rb=vt+2*sc,rd=rw*.46,rh=82*sc,apx=rl+rw/2+rd/2,apy=rb-rh-rd*.17;
  x.fillStyle='#9a4426';x.fillRect(rl,rb-6*sc,rw,8*sc);
  x.fillStyle=LG(x,rl,0,rl+rw,0,[[0,'#dd6f40'],[.6,'#b5532f'],[1,'#98421f']]);x.beginPath();x.moveTo(rl,rb-6*sc);x.lineTo(rl+rw,rb-6*sc);x.lineTo(apx,apy);x.closePath();x.fill();
  x.fillStyle='#8a3a1c';x.beginPath();x.moveTo(rl+rw,rb-6*sc);x.lineTo(rl+rw+rd,rb-6*sc-rd*.34);x.lineTo(apx,apy);x.closePath();x.fill();
  x.strokeStyle='rgba(60,20,8,.35)';x.lineWidth=1.3*sc;for(let i=1;i<9;i++){const t=i/9;x.beginPath();x.moveTo(rl+rw*t,rb-6*sc);x.lineTo(apx+(rl+rw*t-apx)*.05,apy);x.stroke();}
  x.fillStyle='#d9c08a';x.fillRect(apx-2.2*sc,apy-44*sc,4.4*sc,46*sc);x.beginPath();x.arc(apx,apy-46*sc,6*sc,0,TAU);x.fill();
}

function build(q,env){
  const [a,ax]=K.layer(q),[b,bx]=K.layer(q),[f,fx]=K.layer(q),[c3,cx]=K.layer(q);L.sea=a;L.back=b;L.front=f;L.fore=c3;const r=rnd(12);
  lit=[];lampPts=[];tops=[];footings=[];
  // ---------- water: navy open sea, turquoise/green bay
  ax.fillStyle=LG(ax,0,HOR,0,MAPB,[[0,'#2d7aa0'],[.18,'#143c60'],[1,'#1b5a6e']]);ax.fillRect(0,HOR,W,MAPB-HOR);
  ax.fillStyle=LG(ax,0,0,W,0,[[0,'rgba(24,60,90,0)'],[.5,'rgba(24,60,90,0)'],[1,'rgba(10,36,66,.55)']]);ax.fillRect(0,HOR,W,MAPB-HOR);
  const patch=(x,y,rx,ry,col)=>{ax.save();ax.translate(x,y);ax.scale(1,ry/rx);ax.fillStyle=RG(ax,0,0,10,rx,[[0,col],[1,'rgba(40,160,150,0)']]);ax.fillRect(-rx,-rx,rx*2,rx*2);ax.restore();};
  patch(760,700,900,520,'rgba(60,190,168,.95)');patch(1180,820,700,300,'rgba(46,160,130,.85)');patch(380,600,420,200,'rgba(80,205,185,.8)');
  ax.fillStyle=LG(ax,0,HOR,0,HOR+40,[[0,'rgba(210,228,240,.85)'],[1,'rgba(210,228,240,0)']]);ax.fillRect(0,HOR,W,40);
  // ---------- far city on the left shore: cream apartment blocks and hotels
  ax.fillStyle='rgba(168,186,200,.7)';ax.fillRect(560,HOR-2,520,5);for(let x=700;x<1000;x+=14+r()*10){const h=4+r()*10;ax.fillRect(x,HOR-h,10,h+2);}
  const cream=['#e9dec0','#e0d2ae','#efe6cd','#d8c8a2'];
  const block=(x,w,top,bot,col,wins)=>{ax.fillStyle=LG(ax,x,0,x+w,0,[[0,col],[1,'#c9b98f']]);ax.fillRect(x,top,w,bot-top);ax.fillStyle='rgba(60,45,25,.18)';ax.fillRect(x+w-5,top,5,bot-top);
    ax.fillStyle='rgba(60,45,25,.16)';for(let yy=top+16;yy<bot-4;yy+=16)ax.fillRect(x,yy,w,2);
    if(wins)for(let yy=top+8;yy<bot-14;yy+=16)for(let xx=x+7;xx<x+w-8;xx+=13){ax.fillStyle='rgba(60,80,95,.55)';ax.fillRect(xx,yy,7,8);lit.push([xx,yy,7,8,r()]);}};
  block(40,290,64,456,'#e8dcb8',true);
  ax.fillStyle='#d2c196';ax.fillRect(34,58,302,10);
  block(0,60,200,470,'#e0d2ae',true);block(330,70,230,458,'#eadfc2',true);block(398,52,296,452,'#d9c9a2',true);
  block(452,64,330,452,'#efe6cd',true);block(520,46,372,450,'#e3d6b4',true);block(570,70,392,446,'#f0e6cb',true);block(646,56,356,450,'#dccda6',false);
  for(const [x,w,t] of [[700,60,396],[764,70,408],[838,60,416],[904,52,424],[960,70,430]])block(x,w,t,456,cream[r()*4|0],false);
  ax.fillStyle='#b5603a';for(const [x,w,t] of [[570,70,392],[700,60,396],[764,70,408]])ax.fillRect(x-3,t-8,w+6,9);
  ax.fillStyle='#2f6f8f';ax.fillRect(412,318,94,50);ax.fillStyle='#f4f1e6';ax.fillRect(418,324,60,5);ax.fillRect(418,334,44,4);
  ax.fillStyle=LG(ax,0,450,0,470,[[0,'#e6d8ae'],[1,'#a99870']]);ax.fillRect(330,448,720,14);
  // ---------- sandy cove (left) with the curved cabana building and the long wooden pier
  ax.fillStyle=LG(ax,0,470,0,620,[[0,'#e9d9a8'],[1,'#cdbb84']]);
  ax.beginPath();ax.moveTo(0,470);ax.lineTo(330,470);ax.quadraticCurveTo(300,530,160,566);ax.quadraticCurveTo(70,590,0,604);ax.closePath();ax.fill();
  ax.strokeStyle='rgba(255,255,255,.65)';ax.lineWidth=5;ax.beginPath();ax.moveTo(330,476);ax.quadraticCurveTo(300,536,160,572);ax.quadraticCurveTo(70,596,0,610);ax.stroke();
  ax.save();ax.beginPath();ax.moveTo(0,396);ax.quadraticCurveTo(250,396,360,470);ax.lineTo(330,486);ax.quadraticCurveTo(230,432,0,438);ax.closePath();
  ax.fillStyle=LG(ax,0,396,0,490,[[0,'#f0e3b8'],[1,'#d6c590']]);ax.fill();ax.clip();
  for(let i=0;i<5;i++){ax.fillStyle=i%2?'rgba(120,95,40,.45)':'rgba(255,255,255,.4)';ax.fillRect(0,396+i*13,400,5);}
  ax.restore();
  const pier=[[250,560],[640,520]];
  ax.fillStyle='rgba(30,25,15,.28)';ax.beginPath();ax.moveTo(pier[0][0],pier[0][1]+6);ax.lineTo(pier[1][0],pier[1][1]+6);ax.lineTo(pier[1][0],pier[1][1]+13);ax.lineTo(pier[0][0],pier[0][1]+13);ax.fill();
  ax.fillStyle='#8f6e46';ax.beginPath();ax.moveTo(pier[0][0],pier[0][1]-2);ax.lineTo(pier[1][0],pier[1][1]-4);ax.lineTo(pier[1][0],pier[1][1]+4);ax.lineTo(pier[0][0],pier[0][1]+6);ax.fill();
  ax.strokeStyle='#4a3622';ax.lineWidth=2;for(let i=0;i<=26;i++){const t=i/26,px=pier[0][0]+(pier[1][0]-pier[0][0])*t,py=pier[0][1]+(pier[1][1]-pier[0][1])*t;ax.beginPath();ax.moveTo(px,py+5);ax.lineTo(px,py+16);ax.stroke();}
  ax.fillStyle='#e9dcb8';ax.fillRect(612,486,34,28);ax.fillStyle='#b5532f';ax.beginPath();ax.moveTo(606,488);ax.lineTo(629,470);ax.lineTo(652,488);ax.fill();
  // breakwater: a rubble spit curving out from the far shore on the sea side of the bridge
  for(let i=0;i<150;i++){const t=i/149,x=1010+t*420,y=452+Math.pow(t,1.4)*44,rad=(7+t*7)+r()*8;
    ax.fillStyle='rgba(20,40,60,.25)';ax.beginPath();ax.ellipse(x+3,y+rad*.6,rad*1.2,rad*.45,0,0,TAU);ax.fill();
    ax.fillStyle=r()<.5?'#6f737b':'#8c9097';ax.beginPath();ax.ellipse(x+(r()-.5)*22,y+(r()-.5)*10,rad,rad*.62,r()*.6,0,TAU);ax.fill();
    ax.fillStyle='rgba(255,255,255,.25)';ax.beginPath();ax.ellipse(x-2,y-rad*.25,rad*.5,rad*.2,0,0,TAU);ax.fill();}
  ax.fillStyle=LG(ax,0,0,420,0,[[0,'rgba(212,226,238,.28)'],[1,'rgba(212,226,238,0)']]);ax.fillRect(0,0,420,MAPB);
  // ---------- bridge back layer: sea-side towers, piers, deck face, deck surface, sea-side balustrade
  const ut=[.05,.78];
  for(const u of ut){const p=P(u,1.16,0);tower(bx,p[0],p[1],S(u));}
  for(const u of [.09,.22,.38,.58,.74]){const s=S(u),p=P(u,-.9,-TH),w=54*s;
    bx.fillStyle=LG(bx,p[0]-w/2,0,p[0]+w/2,0,[[0,'#d8cfb8'],[1,'#9d957f']]);bx.fillRect(p[0]-w/2,p[1],w,PIER*s);
    bx.fillStyle='rgba(255,255,255,.25)';bx.fillRect(p[0]-w/2,p[1],7*s,PIER*s);
    bx.fillStyle='#b9b09a';bx.fillRect(p[0]-w*.75,p[1]+PIER*s-14*s,w*1.5,18*s);footings.push([p[0],p[1]+PIER*s+2*s,s]);}
  const step=.01,U0=-.05;
  const edge=(tg,v,h,move)=>{for(let u=U0;u<=UMAX;u+=step){const p=P(u,v,h);(move&&u<=U0+1e-9)?tg.moveTo(p[0],p[1]):tg.lineTo(p[0],p[1]);}};
  const edgeR=(tg,v,h)=>{for(let u=UMAX;u>=U0;u-=step){const p=P(u,v,h);tg.lineTo(p[0],p[1]);}};
  bx.beginPath();edge(bx,-1,0,true);edgeR(bx,-1,-TH);bx.closePath();
  bx.fillStyle=LG(bx,0,300,0,900,[[0,'#cfc3a0'],[1,'#a79a76']]);bx.fill();
  bx.strokeStyle='rgba(60,45,25,.3)';bx.lineWidth=1.5;bx.beginPath();edge(bx,-1,-TH*.7,true);bx.stroke();
  bx.beginPath();edge(bx,-1,0,true);edgeR(bx,1,0);bx.closePath();bx.fillStyle=LG(bx,0,420,0,860,[[0,'#575b66'],[1,'#454952']]);bx.fill();
  for(const [v0,v1] of [[-1,-.9],[.9,1]]){for(let j=0;j<90;j++){const ua=uAt(j,90),ub=uAt(j+1,90);if(ub<U0)continue;const a=P(ua,v0,0),b2=P(ub,v0,0),c2=P(ub,v1,0),d=P(ua,v1,0);
    bx.fillStyle=j%2?'#f2f0ea':'#c8402f';bx.beginPath();bx.moveTo(a[0],a[1]);bx.lineTo(b2[0],b2[1]);bx.lineTo(c2[0],c2[1]);bx.lineTo(d[0],d[1]);bx.fill();}}
  bx.lineCap='butt';for(const [v,dash] of [[-.55,1],[-.2,1],[0,0],[.2,1],[.55,1]]){for(let j=0;j<120;j++){if(dash&&j%2)continue;const ua=uAt(j,120,1.5),ub=uAt(j+(dash?.5:1),120,1.5);if(ub<U0)continue;const a=P(ua,v,0),b2=P(ub,v,0);bx.strokeStyle=v===0?'#e8c84a':'rgba(255,255,255,.8)';bx.lineWidth=Math.max(1,2.4*S(ua));bx.beginPath();bx.moveTo(a[0],a[1]);bx.lineTo(b2[0],b2[1]);bx.stroke();}}
  const baluster=(v,tg)=>{const Hb=28;
    tg.beginPath();edge(tg,v,Hb,true);edgeR(tg,v,Hb-5);tg.closePath();tg.fillStyle='#ecdfb2';tg.fill();
    tg.beginPath();edge(tg,v,0,true);edgeR(tg,v,5);tg.closePath();tg.fillStyle='#d4c48c';tg.fill();
    tg.strokeStyle='rgba(120,100,60,.55)';tg.lineWidth=1.6;for(const hh of [11,19]){tg.beginPath();edge(tg,v,hh,true);tg.stroke();}
    for(let j=0;j<60;j++){const u=uAt(j,60,1.7);if(u<-.04)continue;const s=S(u),p=P(u,v,0),w=7*s;tg.fillStyle=LG(tg,p[0]-w/2,0,p[0]+w/2,0,[[0,'#f6ecc4'],[1,'#b9a672']]);tg.fillRect(p[0]-w/2,p[1]-(Hb+7)*s,w,(Hb+9)*s);tg.fillStyle='#e0d1a0';tg.fillRect(p[0]-w*.7,p[1]-(Hb+9)*s,w*1.4,3*s);}
  };
  baluster(1,bx);baluster(-1,fx);
  for(const [v,tg] of [[1.0,bx],[-1.0,fx]]){for(let j=1;j<24;j++){const u=uAt(j,24,1.5);if(u<0)continue;const s=S(u),p=P(u,v,0),hh=118*s;
    tg.fillStyle='#3a3d44';tg.fillRect(p[0]-2.4*s,p[1]-hh,4.8*s,hh);tg.fillRect(p[0]-5*s,p[1]-8*s,10*s,8*s);
    tg.strokeStyle='#3a3d44';tg.lineWidth=2.6*s;tg.beginPath();tg.moveTo(p[0],p[1]-hh+4*s);tg.lineTo(p[0]-16*s,p[1]-hh-6*s);tg.moveTo(p[0],p[1]-hh+4*s);tg.lineTo(p[0]+16*s,p[1]-hh-6*s);tg.stroke();
    tg.fillStyle='#fff3c4';tg.beginPath();tg.ellipse(p[0]-17*s,p[1]-hh-4*s,5*s,3.4*s,0,0,TAU);tg.fill();tg.beginPath();tg.ellipse(p[0]+17*s,p[1]-hh-4*s,5*s,3.4*s,0,0,TAU);tg.fill();
    lampPts.push([p[0]-17*s,p[1]-hh-4*s,s],[p[0]+17*s,p[1]-hh-4*s,s]);}}
  // ---------- front layer: bay-side towers stand in front of traffic
  for(const u of ut){const p=P(u,-1.16,0);tower(fx,p[0],p[1],S(u));}
  // ---------- foreground terrace: balustrade and the walking strip
  K.promenade(cx,GR,'#d9cfb2','#c8bd9e',3);
  cx.fillStyle=LG(cx,0,GR-64,0,GR-54,[[0,'#f4ecd2'],[1,'#d6caa8']]);cx.fillRect(0,GR-64,W,10);
  cx.fillStyle='rgba(60,45,25,.3)';cx.fillRect(0,GR-54,W,4);
  for(let x=0;x<W;x+=34){cx.fillStyle=LG(cx,x,0,x+10,0,[[0,'#efe5c6'],[1,'#b9ad8a']]);cx.beginPath();cx.moveTo(x+3,GR-50);cx.quadraticCurveTo(x+9,GR-30,x+3,GR-22);cx.lineTo(x+12,GR-22);cx.quadraticCurveTo(x+6,GR-30,x+12,GR-50);cx.fill();cx.fillRect(x+1,GR-22,13,22);}
  cx.fillStyle='#e8dec0';cx.fillRect(0,GR-8,W,8);
  ready=true;
}

function car(c,v){
  const u=v.u,s=S(u),p=P(u,v.v,0);
  c.save();c.translate(p[0],p[1]);c.rotate(ANG*.6);c.scale(v.dir*s*1.05,s*1.05);
  const w=v.bus?96:62,h=v.bus?42:24;
  c.fillStyle='rgba(0,0,0,.3)';c.fillRect(-w/2,-2,w+6,5);
  c.fillStyle=v.c;rr(c,-w/2,-h,w,h-5,5);c.fill();
  if(!v.bus){c.beginPath();c.moveTo(-w*.28,-h);c.quadraticCurveTo(-w*.18,-h-14,-w*.04,-h-14);c.lineTo(w*.18,-h-14);c.quadraticCurveTo(w*.3,-h-10,w*.34,-h);c.fill();c.fillStyle='rgba(30,45,60,.78)';c.fillRect(-w*.2,-h-11,w*.5,11);}
  else{c.fillStyle='rgba(30,45,60,.82)';for(let i=-w/2+6;i<w/2-14;i+=18)c.fillRect(i,-h+6,13,14);}
  c.fillStyle='#14161a';for(const wx of [-w*.28,w*.28]){c.beginPath();c.arc(wx,-2,5.5,0,TAU);c.fill();}
  c.fillStyle='#fff3c0';c.fillRect(w/2-3,-h*.5,4,4);c.fillStyle='#e03a30';c.fillRect(-w/2-1,-h*.5,3,4);
  c.restore();}

function draw(c,env){
  if(!ready)return;
  const t=env.t,DT=env.DT;
  c.drawImage(L.sea,0,0,W,H);
  K.waves(c,t,env,HOR+18,MAPB-10,{lines:12,amp:.8,hi:.55});
  c.drawImage(L.back,0,0,W,H);
  c.save();c.lineWidth=2.4;
  for(const f of footings){for(let k=0;k<2;k++){const ph=(t*.45+k*.5+f[0]*.003)%1;c.strokeStyle=`rgba(255,255,255,${.6*(1-ph)})`;c.beginPath();c.ellipse(f[0],f[1],(40+ph*46)*f[2]*1.3,(10+ph*14)*f[2],0,0,TAU);c.stroke();}}
  c.restore();
  c.save();c.setLineDash([16,20]);c.lineDashOffset=-t*9;c.strokeStyle='rgba(255,255,255,.6)';c.lineWidth=4;c.beginPath();c.moveTo(1020,474);c.quadraticCurveTo(1200,486,1420,512);c.stroke();c.restore();
  for(const v of cars){v.u+=v.dir*v.sp*DT*(.12+S(v.u)*.55)*.5;if(v.u>1.18)v.u=-.04;if(v.u<-.05)v.u=1.16;}
  const sorted=cars.slice().sort((a,b)=>a.u-b.u);for(const v of sorted)car(c,v);
  c.drawImage(L.front,0,0,W,H);
  c.drawImage(L.fore,0,0,W,H);
}

function lights(c,env){
  const n=env.n,t=env.t,p=env.p;c.save();c.beginPath();c.rect(0,0,W,MAPB);c.clip();c.globalAlpha=Math.min(1,n*(1-p*.3));
  c.fillStyle='#ffd878';for(const w of lit)if(w[4]<.3)c.fillRect(w[0],w[1],w[2],w[3]);
  c.save();c.globalAlpha*=.5;for(const w of tops)c.fillRect(w[0],w[1],w[2],w[3]);c.restore();
  c.globalCompositeOperation='lighter';
  for(const l of lampPts)K.glow(c,l[0],l[1],26*l[2]+12,'255,226,150',.7);
  for(let u=0;u<1.1;u+=.06){const q=P(u,-1,0),s=S(u);c.fillStyle='rgba(255,215,140,.16)';c.fillRect(q[0]-8*s+Math.sin(t*1.3+u*9)*3,q[1]+TH*s+PIER*s*.9+((u*37)%1)*50*s,14*s,2.5);}
  for(const v of cars){const q=P(v.u,v.v,0),s=S(v.u);K.glow(c,q[0]+v.dir*30*s,q[1]-12*s,32*s+8,v.dir>0?'255,246,206':'255,90,70',v.dir>0?.8:.5);}
  for(const u of [.05,.78])for(const sg of [-1,1]){const q=P(u,sg*1.16,0),s=S(u);c.fillStyle=LG(c,0,q[1],0,q[1]-520*s,[[0,'rgba(255,200,110,.45)'],[1,'rgba(255,200,110,0)']]);c.beginPath();c.moveTo(q[0]-90*s,q[1]);c.lineTo(q[0]+90*s,q[1]);c.lineTo(q[0]+120*s,q[1]-520*s);c.lineTo(q[0]-120*s,q[1]-520*s);c.fill();}
  c.restore();
  c.globalAlpha=Math.min(1,n);c.globalCompositeOperation='lighter';
  for(const x of [240,820,1400,1880])K.glow(c,x,GR-30,150,'255,225,150',.35);
}

window.registerScene({id:'stanley',title:'Stanley Bridge',build,draw,lights});
})();
