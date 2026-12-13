/* Raml Station: the downtown tram hub. Colonial balcony facades, the station hall with its clock,
   blue-and-cream classic trams and yellow articulated trams, black-and-yellow taxis, shoppers on the pavement. */
(function(){
'use strict';
const K=window.AlxKit,W=K.W,H=K.H,TAU=K.TAU,LG=K.LG,RG=K.RG,rr=K.rr,rnd=K.rnd,GR=K.GROUND;
const ST=846,ROAD1=906;             // street level (building bases) and kerb
let L={},lit=[],shops=[],lampsR=[],ready=false;
const taxis=[];{const r=rnd(31);for(let i=0;i<5;i++)taxis.push({x:r()*W,sp:(60+r()*40)*(i%2?1:-1),v:i%3,ph:r()});}
const walkers=[];{const r=rnd(15);for(let i=0;i<9;i++)walkers.push({x:r()*W,sp:(9+r()*11)*(r()<.5?-1:1),h:38+r()*10,ph:r()*6,c:['#3b3f4a','#5a4a3c','#2f4a5a','#6a3f3f','#4b4b55','#7a5a6a'][i%6]});}
const pigeons=[];{const r=rnd(9);for(let i=0;i<7;i++)pigeons.push({x:300+r()*1300,y:GR+30+r()*60,ph:r()*6});}

/* ---- trams (same art as the Corniche scene) ---- */
const TRL=[780,700];
function trLayout(k,X){if(k===0){const a=[],g=15;let x=X;for(let i=0;i<3;i++){a.push({x,w:250,front:i===2});x+=250+g;}return a;}return [{x:X,w:300,front:false},{x:X+322,w:378,front:true}];}
function trWins(k,cr,Y){const r=[];let door=null;
  if(k===0){const end=cr.front?cr.x+cr.w-76:cr.x+cr.w-14,dx=cr.x+cr.w*.42;door=dx;for(let x=cr.x+14;x+36<=end;x+=44){if(x+36>dx-4&&x<dx+44)continue;r.push([x,Y+12,36,28]);}}
  else{const end=cr.front?cr.x+cr.w-70:cr.x+cr.w-12;for(let x=cr.x+12;x+64<=end;x+=72)r.push([x,Y+16,64,28]);}
  return {r,door};}
function drawTram(c,tr,lit){
  const X=tr.x,Y=796,k=tr.kind,Ln=TRL[k],cars=trLayout(k,X);
  c.save();if(tr.dir<0){c.translate(X+Ln/2,0);c.scale(-1,1);c.translate(-(X+Ln/2),0);}
  if(!lit){
    c.fillStyle='rgba(0,0,0,.28)';c.beginPath();c.ellipse(X+Ln/2,ROAD1-14,Ln/2,8,0,0,TAU);c.fill();
    const fc=cars[cars.length-1],px=fc.x+fc.w*(k?.45:.3);
    c.strokeStyle='rgba(30,30,36,.85)';c.lineWidth=2;c.beginPath();c.moveTo(px,Y-4);c.lineTo(px-24,Y-28);c.lineTo(px+14,Y-28);c.lineTo(px,Y-4);c.stroke();
    c.strokeStyle='#222';c.lineWidth=4;c.beginPath();c.moveTo(px-32,Y-29);c.lineTo(px+22,Y-29);c.stroke();
    cars.forEach((cr,i)=>{const bw=cr.w,w=trWins(k,cr,Y);
      c.fillStyle='#262a32';for(const bx of [cr.x+22,cr.x+bw-92]){rr(c,bx,Y+76,70,12,5);c.fill();c.fillStyle='#14161a';for(const wx of [bx+12,bx+58]){c.beginPath();c.arc(wx,Y+88,9,0,TAU);c.fill();}c.fillStyle='#262a32';}
      if(k===0){
        c.fillStyle=LG(c,0,Y+44,0,Y+84,[[0,'#3a6fc4'],[1,'#234d99']]);rr(c,cr.x,Y+44,bw,40,6);c.fill();
        c.fillStyle=LG(c,0,Y,0,Y+52,[[0,'#f8efc8'],[1,'#e8dba5']]);rr(c,cr.x,Y,bw,52,12);c.fill();
        c.fillStyle='#2b5cb0';rr(c,cr.x,Y-5,bw,13,7);c.fill();
        c.fillStyle='#1c2430';c.fillRect(cr.x+10,Y+84,bw-20,5);
        for(const q of w.r){c.fillStyle='#e6d8a2';rr(c,q[0]-2,q[1]-2,q[2]+4,q[3]+4,3);c.fill();c.fillStyle='#34424f';rr(c,q[0],q[1],q[2],q[3],2);c.fill();
          c.fillStyle='#e0cf93';c.fillRect(q[0],q[1],q[2],10);c.fillStyle='rgba(120,100,50,.5)';for(let s=3;s<10;s+=3)c.fillRect(q[0],q[1]+s,q[2],1);
          c.fillStyle='rgba(255,255,255,.18)';c.beginPath();c.moveTo(q[0]+6,q[1]+q[3]);c.lineTo(q[0]+16,q[1]+10);c.lineTo(q[0]+22,q[1]+10);c.lineTo(q[0]+12,q[1]+q[3]);c.fill();}
        c.fillStyle='#f0e4b4';rr(c,w.door-3,Y+6,46,78,3);c.fill();c.fillStyle='#262d36';rr(c,w.door,Y+9,40,75,2);c.fill();
        c.fillStyle='#8fa0ae';c.fillRect(w.door+19,Y+12,2,70);
        c.fillStyle='#e8eef7';c.beginPath();c.arc(cr.x+bw*.78,Y+64,6,0,TAU);c.fill();c.strokeStyle='#2b5cb0';c.lineWidth=2;c.stroke();
        if(cr.front){c.fillStyle=LG(c,0,Y+8,0,Y+44,[[0,'#7fa4bf'],[1,'#34424f']]);rr(c,cr.x+bw-68,Y+8,58,38,7);c.fill();
          c.fillStyle='rgba(255,255,255,.3)';c.beginPath();c.moveTo(cr.x+bw-60,Y+44);c.lineTo(cr.x+bw-44,Y+10);c.lineTo(cr.x+bw-36,Y+10);c.lineTo(cr.x+bw-52,Y+44);c.fill();
          c.fillStyle='#fff6c8';c.beginPath();c.arc(cr.x+bw-9,Y+66,5,0,TAU);c.fill();
          c.fillStyle='#f3f3ee';rr(c,cr.x+bw-62,Y+60,24,10,2);c.fill();}
      }else{
        c.fillStyle=LG(c,0,Y,0,Y+84,[[0,'#f8c43a'],[1,'#e19f12']]);rr(c,cr.x,Y,bw,84,12);c.fill();
        c.fillStyle='#d9960f';rr(c,cr.x+4,Y-4,bw-8,9,4);c.fill();
        c.fillStyle='#c98a10';c.fillRect(cr.x+10,Y+84,bw-20,5);
        c.fillStyle='#32363a';rr(c,cr.x+8,Y+11,bw-(cr.front?62:16),38,8);c.fill();
        for(const q of w.r){c.fillStyle=LG(c,0,q[1],0,q[1]+q[3],[[0,'#33485a'],[1,'#1b2630']]);rr(c,q[0],q[1],q[2],q[3],3);c.fill();
          c.fillStyle='rgba(255,255,255,.16)';c.beginPath();c.moveTo(q[0]+8,q[1]+q[3]);c.lineTo(q[0]+22,q[1]);c.lineTo(q[0]+32,q[1]);c.lineTo(q[0]+18,q[1]+q[3]);c.fill();}
        if(cr.front){c.fillStyle='#26292d';c.beginPath();c.moveTo(cr.x+bw-62,Y+10);c.quadraticCurveTo(cr.x+bw-16,Y+6,cr.x+bw-9,Y+34);c.lineTo(cr.x+bw-10,Y+64);c.lineTo(cr.x+bw-56,Y+64);c.closePath();c.fill();
          c.fillStyle=LG(c,0,Y+14,0,Y+58,[[0,'#4a6075'],[1,'#222c35']]);c.beginPath();c.moveTo(cr.x+bw-54,Y+16);c.quadraticCurveTo(cr.x+bw-20,Y+13,cr.x+bw-15,Y+34);c.lineTo(cr.x+bw-16,Y+56);c.lineTo(cr.x+bw-50,Y+56);c.closePath();c.fill();
          c.fillStyle='#fff6c8';c.beginPath();c.arc(cr.x+bw-12,Y+70,4,0,TAU);c.fill();}
        else{c.fillStyle='#3a3d41';c.font='bold 13px sans-serif';c.textAlign='center';c.textBaseline='middle';
          const lx=cr.x+bw*.5,ly=Y+66;if(tr.dir<0){c.save();c.translate(lx,ly);c.scale(-1,1);c.fillText('Alexandria',0,0);c.restore();}else c.fillText('Alexandria',lx,ly);}
      }
      if(i>0){const gx=cars[i-1].x+cars[i-1].w,gw=cr.x-gx;c.fillStyle='#2b2e33';rr(c,gx-1,Y+6,gw+2,76,3);c.fill();
        if(k===1){c.fillStyle='#454a51';for(let s=3;s<gw-2;s+=5)c.fillRect(gx+s,Y+8,2,72);}}
    });
  }else{
    cars.forEach(cr=>{const w=trWins(k,cr,Y);c.fillStyle='#ffe69a';for(const q of w.r){rr(c,q[0],q[1],q[2],q[3],3);c.fill();}
      if(k===0){c.fillStyle='#ffd980';rr(c,w.door,Y+9,40,75,2);c.fill();}});
    c.fillStyle='#fff8d8';c.beginPath();c.ellipse(X+Ln-6,Y+66,6,8,0,0,TAU);c.fill();
    c.globalCompositeOperation='lighter';
    c.fillStyle=LG(c,X+Ln,0,X+Ln+300,0,[[0,'rgba(255,240,170,.35)'],[1,'rgba(255,240,170,0)']]);c.beginPath();c.moveTo(X+Ln,Y+60);c.lineTo(X+Ln+300,Y+30);c.lineTo(X+Ln+300,Y+100);c.fill();
    c.globalCompositeOperation='source-over';
  }
  c.restore();
}
function tramState(t){const P=45,cyc=Math.floor(t/P),ph=(t%P)/P;if(ph>.7)return null;
  const kind=cyc%3===2?1:0,Ln=TRL[kind],dir=cyc%2?-1:1,f=ph/.7,tot=W+Ln+140,x=dir>0?-Ln-70+f*tot:W+70-f*tot;return {x,dir,kind,L:Ln};}

/* ---- facades ---- */
function facade(x,X,w,top,pal,r,seed,tall){
  x.fillStyle='rgba(40,30,20,.22)';x.fillRect(X+w-2,top,6,ST-top);
  x.fillStyle=LG(x,X,0,X+w,0,[[0,pal[0]],[1,pal[1]]]);x.fillRect(X,top,w,ST-top);
  // cornice + parapet
  x.fillStyle=pal[2];x.fillRect(X-4,top-10,w+8,12);x.fillStyle='rgba(255,255,255,.35)';x.fillRect(X-4,top-10,w+8,3);
  x.fillStyle='rgba(60,40,20,.3)';x.fillRect(X-4,top+2,w+8,3);
  const floors=Math.floor((ST-top-96)/78);
  for(let f=0;f<floors;f++){const fy=top+14+f*78;
    x.fillStyle='rgba(60,45,25,.2)';x.fillRect(X,fy+70,w,3);
    for(let wx=X+16;wx+36<=X+w-8;wx+=58){
      // window with arch head, shutters, balcony
      const dark=r()<.18;x.fillStyle=pal[2];x.fillRect(wx-5,fy+4,46,56);
      x.fillStyle=dark?'#3f5a4a':'#33485a';x.beginPath();x.moveTo(wx,fy+58);x.lineTo(wx,fy+20);x.arc(wx+18,fy+20,18,Math.PI,0);x.lineTo(wx+36,fy+58);x.fill();
      x.fillStyle='rgba(255,255,255,.2)';x.fillRect(wx+4,fy+24,6,32);
      if(r()<.6){x.fillStyle=pal[3];x.fillRect(wx-9,fy+12,8,48);x.fillRect(wx+37,fy+12,8,48);x.fillStyle='rgba(0,0,0,.2)';for(let s=16;s<58;s+=5){x.fillRect(wx-9,fy+s,8,1);x.fillRect(wx+37,fy+s,8,1);}}
      x.fillStyle='#2b2f36';x.fillRect(wx-8,fy+58,52,3);x.strokeStyle='#2b2f36';x.lineWidth=2;for(let b=wx-6;b<wx+44;b+=7){x.beginPath();x.moveTo(b,fy+58);x.lineTo(b,fy+70);x.stroke();}
      x.fillRect(wx-8,fy+69,52,3);
      lit.push([wx,fy+22,36,36,r()]);
      if(r()<.12){x.fillStyle='#d8d8d4';x.fillRect(wx+10,fy+66,26,16);x.fillStyle='#8a8a86';x.fillRect(wx+13,fy+70,20,2);}
    }}
  // ground-floor shops with awnings
  const aw=['#e5533d','#2f7fb0','#4aa56b','#d9a022','#8a4fa8','#e07a2e'];
  for(let sx=X+8;sx+78<=X+w-4;sx+=94){const ac=aw[r()*aw.length|0];
    x.fillStyle='#2a2f38';x.fillRect(sx,ST-84,78,84);
    x.fillStyle=LG(x,0,ST-80,0,ST-4,[[0,'#52606c'],[1,'#27323c']]);x.fillRect(sx+4,ST-76,70,70);
    shops.push([sx+4,ST-76,70,70,r()]);
    x.fillStyle=ac;x.beginPath();x.moveTo(sx-6,ST-84);x.lineTo(sx+84,ST-84);x.lineTo(sx+76,ST-60);x.lineTo(sx-2,ST-60);x.fill();
    for(let s=0;s<84;s+=14){x.fillStyle='rgba(255,255,255,.35)';x.fillRect(sx-6+s,ST-84,7,24);}
    x.fillStyle='#f4efe0';x.fillRect(sx+10,ST-98,58,12);x.fillStyle='#35302a';x.fillRect(sx+14,ST-95,50,2);x.fillRect(sx+14,ST-90,34,2);}
  x.fillStyle='rgba(60,45,25,.3)';x.fillRect(X,ST-3,w,3);
}

function build(q,env){
  const [a,ax]=K.layer(q),[b,bx]=K.layer(q),[c3,cx]=K.layer(q);L.sky=a;L.st=b;L.walk=c3;const r=rnd(88);
  lit=[];shops=[];lampsR=[];
  const pals=[['#efdfb4','#dccb98','#cdb985','#6f9a8a'],['#f1d3b5','#dcb792','#c9a07a','#4f7f95'],['#e8e2cd','#d4cdb2','#bfb797','#7a8f6a'],['#f2e6bd','#dfce96','#d0bc7e','#a05a3c'],['#e3d0c4','#cdb3a4','#bb9d8c','#4a6f8a']];
  // buildings (taller toward the right; low and calm on the left)
  let X=-10,i=0;
  while(X<W){const w=(i%4===1?250:210+(r()*70|0)),skip=(X>760&&X<1380);
    if(!skip){const top=X<420?ST-340+(r()*40|0):ST-420-(r()*120|0);facade(bx,X,w,top,pals[r()*pals.length|0],r,i);}
    X+=w+(r()<.3?6:0);i++;}
  // station hall (center), neoclassical with clock
  const hx=760,hw=620,ht=ST-360;
  bx.fillStyle='rgba(40,30,20,.22)';bx.fillRect(hx+hw-2,ht-60,8,ST-ht+60);
  bx.fillStyle=LG(bx,hx,0,hx+hw,0,[[0,'#f4ead0'],[1,'#e2d3a8']]);bx.fillRect(hx,ht,hw,ST-ht);
  bx.fillStyle='#d2c08a';bx.fillRect(hx-10,ht-16,hw+20,18);bx.fillStyle='rgba(255,255,255,.4)';bx.fillRect(hx-10,ht-16,hw+20,3);
  // central pediment + clock
  bx.fillStyle='#ecdfba';bx.beginPath();bx.moveTo(hx+190,ht-16);bx.lineTo(hx+310,ht-120);bx.lineTo(hx+430,ht-16);bx.fill();
  bx.fillStyle='#fff';bx.beginPath();bx.arc(hx+310,ht-64,30,0,TAU);bx.fill();bx.strokeStyle='#3a3228';bx.lineWidth=4;bx.stroke();
  bx.lineWidth=2;for(let h=0;h<12;h++){const an=h/12*TAU;bx.beginPath();bx.moveTo(hx+310+Math.cos(an)*24,ht-64+Math.sin(an)*24);bx.lineTo(hx+310+Math.cos(an)*28,ht-64+Math.sin(an)*28);bx.stroke();}
  L.clock=[hx+310,ht-64];
  // columns and tall arched openings
  for(let i2=0;i2<6;i2++){const cxx=hx+70+i2*96;bx.fillStyle=LG(bx,cxx-12,0,cxx+12,0,[[0,'#fbf5e2'],[1,'#c9b98c']]);bx.fillRect(cxx-12,ht+40,24,ST-ht-40);
    bx.fillStyle='#d2c08a';bx.fillRect(cxx-16,ht+34,32,10);}
  for(let i2=0;i2<5;i2++){const cxx=hx+118+i2*96;bx.fillStyle='#2a2f38';bx.beginPath();bx.moveTo(cxx-30,ST);bx.lineTo(cxx-30,ht+150);bx.arc(cxx,ht+150,30,Math.PI,0);bx.lineTo(cxx+30,ST);bx.fill();
    bx.fillStyle=LG(bx,0,ht+130,0,ST,[[0,'#6a7a86'],[1,'#2a343e']]);bx.beginPath();bx.moveTo(cxx-24,ST);bx.lineTo(cxx-24,ht+150);bx.arc(cxx,ht+150,24,Math.PI,0);bx.lineTo(cxx+24,ST);bx.fill();
    shops.push([cxx-22,ht+160,44,ST-ht-160,.2+i2*.1]);
    bx.fillStyle='#d2c08a';bx.beginPath();bx.arc(cxx,ht+150,36,Math.PI,0);bx.lineTo(cxx+30,ht+150);bx.arc(cxx,ht+150,30,0,Math.PI,true);bx.fill();
    // upper windows
    bx.fillStyle='#33485a';bx.beginPath();bx.moveTo(cxx-16,ht+110);bx.lineTo(cxx-16,ht+60);bx.arc(cxx,ht+60,16,Math.PI,0);bx.lineTo(cxx+16,ht+110);bx.fill();lit.push([cxx-14,ht+56,28,52,.15+i2*.14]);}
  // station sign band
  bx.fillStyle='#1f3b5c';rr(bx,hx+60,ht+8,hw-120,28,4);bx.fill();bx.fillStyle='#f4ead0';bx.font='bold 20px sans-serif';bx.textAlign='center';bx.textBaseline='middle';bx.fillText('RAML STATION',hx+hw/2,ht+23);
  L.signBand=[hx+60,ht+8,hw-120,28];
  // sky haze behind buildings is the core's sky; a little vertical haze on the far buildings
  // calm veil over the left side (desktop icons)
  bx.fillStyle=LG(bx,0,0,0,0,[[0,'rgba(0,0,0,0)'],[1,'rgba(0,0,0,0)']]);
  bx.fillStyle=LG(bx,0,0,420,0,[[0,'rgba(222,232,242,.5)'],[1,'rgba(222,232,242,0)']]);bx.fillRect(0,0,420,ST);
  // ---------- street
  bx.fillStyle=LG(bx,0,ST,0,ROAD1,[[0,'#5b606e'],[1,'#454a58']]);bx.fillRect(0,ST,W,ROAD1-ST);
  for(let i2=0;i2<500;i2++){bx.fillStyle=r()<.5?'rgba(255,255,255,.05)':'rgba(0,0,0,.08)';bx.fillRect(r()*W,ST+r()*60,2+r()*4,1.5);}
  bx.fillStyle='#b9ae92';bx.fillRect(0,ST-4,W,6);
  for(const ry of [884,896]){bx.fillStyle='#aab0be';bx.fillRect(0,ry,W,3);bx.fillStyle='rgba(0,0,0,.35)';bx.fillRect(0,ry+3,W,2);}
  for(let sx=0;sx<W;sx+=26){bx.fillStyle='rgba(30,25,20,.35)';bx.fillRect(sx,890,9,12);}
  bx.fillStyle='#b9ae92';bx.fillRect(0,ROAD1,W,6);
  // overhead tram wire poles
  for(let x=300;x<W;x+=520){bx.fillStyle='#3a3f48';bx.fillRect(x-3,560,6,ST-560+30);bx.fillRect(x-3,560,60,5);}
  // pavement (walkable strip)
  K.promenade(cx,GR,'#d9cfb2','#c8bd9e',2);
  cx.fillStyle='#f0e8d0';cx.fillRect(0,ROAD1+6,W,6);
  for(const lx of [200,980,1700])lampsR.push(K.lamp(cx,lx,GR,730,lx<1000?1:-1));
  // stop sign + bench
  cx.fillStyle='#2f7fb0';cx.fillRect(1010,GR-130,5,130);rr(cx,992,GR-170,42,40,5);cx.fill();cx.fillStyle='#fff';cx.font='bold 22px sans-serif';cx.textAlign='center';cx.fillText('T',1013,GR-148);
  ready=true;
}

function taxi(c,v,x,y,t){const dir=v.sp>0?1:-1;c.save();c.translate(x,y);c.scale(dir,1);
  c.fillStyle='rgba(0,0,0,.28)';c.beginPath();c.ellipse(0,0,56,5,0,0,TAU);c.fill();
  if(v.v===2){c.fillStyle='#f0f0ec';rr(c,-60,-52,120,46,8);c.fill();c.fillStyle='#2f7fb0';c.fillRect(-60,-30,120,5);c.fillStyle='rgba(30,45,60,.8)';for(let i=-52;i<40;i+=22)c.fillRect(i,-46,17,16);c.fillStyle='rgba(30,45,60,.85)';c.fillRect(42,-46,16,18);}
  else{c.fillStyle='#16181c';rr(c,-56,-30,112,26,7);c.fill();c.fillStyle=v.v?'#f2c14e':'#f2c14e';c.beginPath();c.moveTo(-32,-30);c.quadraticCurveTo(-24,-52,-6,-52);c.lineTo(22,-52);c.quadraticCurveTo(36,-50,42,-30);c.fill();
    c.fillStyle='rgba(30,45,60,.85)';c.fillRect(-18,-48,14,16);c.fillRect(2,-48,22,16);c.fillStyle='#f2c14e';c.fillRect(-56,-22,112,6);}
  c.fillStyle='#0f1114';for(const wx of [-34,34]){c.beginPath();c.arc(wx,-4,10,0,TAU);c.fill();c.fillStyle='#8a8f98';c.beginPath();c.arc(wx,-4,4,0,TAU);c.fill();c.fillStyle='#0f1114';}
  c.fillStyle='#fff3c0';c.fillRect(52,-20,5,5);c.restore();}

function draw(c,env){
  if(!ready)return;
  const t=env.t,DT=env.DT,wd=env.st.wd;
  c.drawImage(L.st,0,0,W,H);
  // taxis and microbuses on the far lane
  for(const v of taxis){v.x+=v.sp*DT;if(v.x>W+160)v.x=-160;if(v.x<-160)v.x=W+160;taxi(c,v,v.x,ST+36+(v.sp>0?0:8),t);}
  // pennants strung between the left buildings
  c.strokeStyle='rgba(50,40,30,.7)';c.lineWidth=1.5;c.beginPath();c.moveTo(60,520);c.quadraticCurveTo(220,560+Math.sin(t*1.2)*4,380,516);c.stroke();
  const cols=['#e5533d','#f2c14e','#2f7fb0','#4aa56b'];for(let i=1;i<10;i++){const u=i/10,x=60+u*320,y=520+4*Math.sin(Math.PI*u)*20*(1)+Math.sin(t*1.5+i)*2+ (u*(1-u))*160*.9;
    c.fillStyle=cols[i%4];c.beginPath();c.moveTo(x-6,y);c.lineTo(x+6,y);c.lineTo(x+Math.sin(t*2.2+i)*2,y+14);c.fill();}
  const tr=tramState(Date.now()/1000);
  if(tr){c.strokeStyle='rgba(30,30,36,.55)';c.lineWidth=2;c.beginPath();c.moveTo(0,768);c.lineTo(W,768);c.stroke();drawTram(c,tr,false);}
  c.drawImage(L.walk,0,0,W,H);
  for(const p of pigeons){const peck=Math.max(0,Math.sin(t*3+p.ph*9));c.fillStyle='#8a8f99';c.beginPath();c.ellipse(p.x,p.y-6+peck*2,7,5,0,0,TAU);c.fill();c.beginPath();c.arc(p.x+5,p.y-10+peck*5,3,0,TAU);c.fill();c.fillStyle='#d8c070';c.fillRect(p.x+7,p.y-10+peck*5,3,1.5);c.strokeStyle='#8a5a4a';c.lineWidth=1;c.beginPath();c.moveTo(p.x,p.y-2);c.lineTo(p.x,p.y+3);c.stroke();}
  for(const w of walkers){w.x+=w.sp*DT;if(w.x>W+30)w.x=-30;if(w.x<-30)w.x=W+30;K.person(c,w.x,GR+16+((w.ph*5)%1)*30,w.h,t,w.ph,w.c,w.sp>0?1:-1);}
  K.palm(c,1870,GR+6,280,-40,t,wd,9,.9);
  L._tr=tr;
}

function lights(c,env){
  const n=env.n,t=env.t,p=env.p;c.globalAlpha=Math.min(1,n*(1-p*.3));
  c.fillStyle='#ffd878';c.globalAlpha*=.85;for(const w of lit)if(w[4]<.26)c.fillRect(w[0],w[1],w[2],w[3]);
  c.fillStyle='#ffd890';for(const s of shops)if(s[4]<.6)c.fillRect(s[0],s[1],s[2],s[3]);
  // sign band and clock
  const sb=L.signBand;c.fillStyle='rgba(255,240,190,.9)';c.font='bold 20px sans-serif';c.textAlign='center';c.textBaseline='middle';c.fillText('RAML STATION',sb[0]+sb[2]/2,sb[1]+15);
  c.fillStyle='rgba(255,246,200,.55)';c.beginPath();c.arc(L.clock[0],L.clock[1],27,0,TAU);c.fill();
  c.globalCompositeOperation='lighter';
  c.fillStyle=LG(c,0,ST-220,0,ST,[[0,'rgba(255,200,120,0)'],[1,'rgba(255,200,120,.22)']]);c.fillRect(0,ST-220,W,220);
  for(const s of shops)if(s[4]<.6)K.glow(c,s[0]+s[2]/2,ST+4,60,'255,215,140',.35);
  for(const l of lampsR){K.glow(c,l[0],l[1],200,'255,225,140',.7);c.save();c.translate(l[0],GR+36);c.scale(1,.28);K.glow(c,0,0,170,'255,225,150',.5);c.restore();}
  const tr=L._tr;if(tr){c.globalCompositeOperation='source-over';drawTram(c,tr,true);}
}

window.registerScene({id:'raml',title:'Raml Station',build,draw,lights});
})();
