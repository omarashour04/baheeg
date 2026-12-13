/* Shared drawing kit for the Alexandria scene modules. Load BEFORE the scene files.
   Everything lives under window.AlxKit. Design space is 1920x1080. */
(function(){
'use strict';
const W=1920,H=1080,TAU=Math.PI*2;
const GROUND=912;                     // top of the flat strip the buddy walks on
const rnd=s=>()=>{s=(s*1664525+1013904223)>>>0;return s/4294967296;};
const clamp=(v,a=0,b=1)=>Math.max(a,Math.min(b,v));
function LG(c,x0,y0,x1,y1,stops){const g=c.createLinearGradient(x0,y0,x1,y1);for(const s of stops)g.addColorStop(s[0],s[1]);return g;}
function RG(c,x,y,r0,r1,stops){const g=c.createRadialGradient(x,y,r0,x,y,r1);for(const s of stops)g.addColorStop(s[0],s[1]);return g;}
function rr(c,x,y,w,h,r){c.beginPath();c.moveTo(x+r,y);c.arcTo(x+w,y,x+w,y+h,r);c.arcTo(x+w,y+h,x,y+h,r);c.arcTo(x,y+h,x,y,r);c.arcTo(x,y,x+w,y,r);c.closePath();}
/* offscreen layer at render scale q (draw it in 1920x1080 coordinates) */
function layer(q){const c=document.createElement('canvas');c.width=Math.round(W*q);c.height=Math.round(H*q);const x=c.getContext('2d');x.setTransform(q,0,0,q,0,0);return [c,x];}
/* blit a static layer */
function blit(c,l){c.drawImage(l,0,0,W,H);}

/* animated sea: horizontal wave lines between y0 and y1 (static gradient is up to the scene) */
function waves(c,t,env,y0,y1,o){o=o||{};
  const wd=env.st.wd,amp=clamp(wd/40+(env.st.storm?.4:0)+env.st.rn*.1),sp=.7+wd/22,n=o.lines||14,x0=o.x0==null?-40:o.x0,x1=o.x1==null?W+40:o.x1;
  c.save();c.lineJoin='round';
  for(let k=0;k<n;k++){const tk=k/(n-1),yy=y0+(y1-y0)*Math.pow(tk,1.25),A=((o.amp||1)*(2+12*tk))*(.55+amp),Lw=80+300*tk;
    for(let pass=0;pass<2;pass++){c.beginPath();
      for(let xx=x0;xx<=x1;xx+=26){const y=yy+pass*4*(.4+tk)+A*Math.sin(xx/Lw*TAU+t*sp*(.6+tk)+k*1.7)+A*.45*Math.sin(xx/(Lw*.43)*TAU-t*sp*.7+k);xx===x0?c.moveTo(xx,y):c.lineTo(xx,y);}
      c.strokeStyle=pass?`rgba(10,70,130,${.1+.08*tk})`:`rgba(255,255,255,${(o.hi||1)*(.1+.2*tk)})`;c.lineWidth=1.4+3.6*tk;c.stroke();}}
  c.restore();}

/* palm tree (sways with wind) */
function palm(c,bx,by,hh,lean,t,wind,seed,sc){
  const r=rnd(seed),sway=Math.sin(t*1.1+seed)*(2+wind/6);sc=sc||1;
  const P=u=>[bx+lean*u*u+sway*u*u*.6,by-hh*u];
  c.fillStyle=LG(c,bx-12,0,bx+12,0,[[0,'#a9774a'],[1,'#6b4423']]);
  c.beginPath();for(let i=0;i<=20;i++){const u=i/20,p=P(u);c.lineTo(p[0]-9*sc+u*4*sc,p[1]);}
  for(let i=20;i>=0;i--){const u=i/20,p=P(u);c.lineTo(p[0]+9*sc-u*4*sc,p[1]);}c.fill();
  c.strokeStyle='rgba(50,30,10,.35)';c.lineWidth=2;
  for(let i=1;i<20;i++){const u=i/20,p=P(u);c.beginPath();c.moveTo(p[0]-8*sc+u*4*sc,p[1]);c.quadraticCurveTo(p[0],p[1]+4,p[0]+8*sc-u*4*sc,p[1]);c.stroke();}
  const T=P(1);
  c.fillStyle='#5a3a1a';for(let i=0;i<4;i++){c.beginPath();c.arc(T[0]-6+i*4,T[1]+8,6*sc,0,TAU);c.fill();}
  for(const a of [-175,-148,-120,-92,-62,-34,-8,18,162]){
    const ang=a*Math.PI/180,L=(130+r()*50)*sc,ex=T[0]+Math.cos(ang)*L+sway*3,ey=T[1]+Math.sin(ang)*L*.45+L*.42;
    const cx=T[0]+Math.cos(ang)*L*.5,cy=T[1]+Math.sin(ang)*L*.7-34*sc+sway;
    c.strokeStyle='#27702f';c.lineWidth=5*sc;c.lineCap='round';c.beginPath();c.moveTo(T[0],T[1]);c.quadraticCurveTo(cx,cy,ex,ey);c.stroke();
    for(let u=.12;u<=1;u+=.06){
      const px=(1-u)*(1-u)*T[0]+2*u*(1-u)*cx+u*u*ex,py=(1-u)*(1-u)*T[1]+2*u*(1-u)*cy+u*u*ey;
      const tx=2*(1-u)*(cx-T[0])+2*u*(ey>0?ex-cx:ex-cx),ty=2*(1-u)*(cy-T[1])+2*u*(ey-cy),tl=Math.hypot(tx,ty)||1;
      const nx=-ty/tl,ny=tx/tl,len=(34-u*20)*sc*(.8+.2*Math.sin(t*2+u*9+a));
      c.strokeStyle=((u*16|0)%2)?'#3aa044':'#2b8a38';c.lineWidth=3.6*sc;
      for(const s of [1,-1]){c.beginPath();c.moveTo(px,py);c.lineTo(px+nx*s*len+tx/tl*14*sc,py+ny*s*len*.9+18*sc*(1-u*.4));c.stroke();}
    }
  }
}

/* fishing/sail boat, d=+1/-1 facing, s=scale */
function boat(c,x,y,d,s,t,col){
  const bob=Math.sin(t*1.3+y)*3*s,roll=Math.sin(t*1.1+y)*.03;
  c.save();c.translate(x,y+bob);c.rotate(roll);c.scale(d,1);
  c.fillStyle='rgba(10,50,90,.25)';c.beginPath();c.ellipse(0,16*s,60*s,5*s,0,0,TAU);c.fill();
  c.fillStyle=LG(c,0,0,0,20*s,[[0,col||'#b04a34'],[1,'#5a2418']]);
  c.beginPath();c.moveTo(-56*s,0);c.quadraticCurveTo(0,8*s,58*s,-6*s);c.quadraticCurveTo(44*s,18*s,0,20*s);c.quadraticCurveTo(-40*s,18*s,-56*s,0);c.fill();
  c.fillStyle='#f4e8c8';c.fillRect(-48*s,2*s,100*s,3*s);
  c.strokeStyle='#4a3420';c.lineWidth=3*s;c.beginPath();c.moveTo(0,0);c.lineTo(2*s,-92*s);c.stroke();
  c.fillStyle=LG(c,0,-90*s,60*s,0,[[0,'#ffffff'],[1,'#e4dcc4']]);
  c.beginPath();c.moveTo(6*s,-90*s);c.quadraticCurveTo(46*s,-44*s,52*s,-6*s);c.lineTo(6*s,-6*s);c.fill();
  c.fillStyle='#f0e6cc';c.beginPath();c.moveTo(-4*s,-84*s);c.quadraticCurveTo(-30*s,-44*s,-44*s,-8*s);c.lineTo(-4*s,-8*s);c.fill();
  c.restore();}

/* tiny walking person silhouette. feet at (x,y), height h */
function person(c,x,y,h,t,ph,col,dir){
  const sw=Math.sin(t*5+ph)*h*.12;c.save();c.translate(x,y);c.scale(dir||1,1);
  c.strokeStyle=col;c.fillStyle=col;c.lineCap='round';c.lineWidth=h*.1;
  c.beginPath();c.moveTo(0,-h*.5);c.lineTo(sw,0);c.moveTo(0,-h*.5);c.lineTo(-sw,0);c.stroke();
  rr(c,-h*.14,-h*.85,h*.28,h*.4,h*.08);c.fill();
  c.beginPath();c.moveTo(0,-h*.75);c.lineTo(-sw*.8,-h*.5);c.moveTo(0,-h*.75);c.lineTo(sw*.8,-h*.5);c.lineWidth=h*.07;c.stroke();
  c.beginPath();c.arc(0,-h*.93,h*.1,0,TAU);c.fill();c.restore();}

/* street lamp (static art). returns the lamp-head light position */
function lamp(c,lx,base,top,dir){dir=dir||1;
  c.fillStyle=LG(c,lx-8,0,lx+8,0,[[0,'#4a5260'],[1,'#20242c']]);
  c.beginPath();c.moveTo(lx-9,base);c.lineTo(lx-5,base-18);c.lineTo(lx-4,top);c.lineTo(lx+4,top);c.lineTo(lx+5,base-18);c.lineTo(lx+9,base);c.fill();
  c.fillStyle='#2c3038';c.fillRect(lx-14,base-24,28,10);
  c.strokeStyle='#2c3038';c.lineWidth=5;c.beginPath();c.moveTo(lx,top+2);c.quadraticCurveTo(lx,top-30,lx+18*dir,top-30);c.stroke();
  c.fillStyle='#2c3038';c.beginPath();c.moveTo(lx+2*dir,top-42);c.lineTo(lx+40*dir,top-42);c.lineTo(lx+34*dir,top-30);c.lineTo(lx+8*dir,top-30);c.fill();
  c.fillStyle=LG(c,0,top-30,0,top-8,[[0,'#fff6c8'],[1,'#ffd884']]);rr(c,dir>0?lx+10:lx-32,top-30,22,24,6);c.fill();
  return [lx+21*dir,top-18];}

/* additive soft glow (night lights) */
function glow(c,x,y,r,col,a){c.fillStyle=RG(c,x,y,1,r,[[0,`rgba(${col},${a})`],[.35,`rgba(${col},${a*.3})`],[1,`rgba(${col},0)`]]);c.fillRect(x-r,y-r,r*2,r*2);}

/* the shared flat promenade (top edge at GROUND) across the full width, with perspective tiles */
function promenade(x,top,c1,c2,seed){
  top=top||GROUND;const r=rnd(seed||5);
  x.fillStyle=LG(x,0,top,0,H,[[0,c1||'#dcd3b8'],[1,c2||'#cdc2a4']]);x.fillRect(0,top,W,H-top);
  x.fillStyle='#f0e8d0';x.fillRect(0,top-5,W,5);x.fillStyle='rgba(60,45,25,.25)';x.fillRect(0,top,W,2);
  x.strokeStyle='rgba(120,100,60,.12)';x.lineWidth=2;
  for(const yy of [top+30,top+72,top+126]){x.beginPath();x.moveTo(0,yy);x.lineTo(W,yy);x.stroke();}
  for(let b=-1200;b<=3200;b+=190){x.beginPath();x.moveTo(960+(b-960)*.18,top);x.lineTo(b,H);x.stroke();}
  for(let i=0;i<220;i++){x.fillStyle=r()<.5?'rgba(255,255,255,.14)':'rgba(120,100,60,.10)';x.beginPath();x.ellipse(r()*W,top+6+r()*(H-top-8),6+r()*14,2+r()*3,0,0,TAU);x.fill();}
}

/* lit windows list helper: win=[x,y,w,h,rand]; draws those whose rand<thresh */
function litWindows(c,list,n,col){c.save();c.fillStyle=col||'#ffd878';for(const w of list)if(w[4]<.4*n)c.fillRect(w[0],w[1],w[2],w[3]);c.restore();}

window.AlxKit={W,H,TAU,GROUND,rnd,clamp,LG,RG,rr,layer,blit,waves,palm,boat,person,lamp,glow,promenade,litWindows};
})();
