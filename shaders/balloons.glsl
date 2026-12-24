//! program balloon lit
//! world dry
//! state cull=none
//! variant USE_INSTANCING
//! vdecl
in vec4 iA;in vec2 iB;flat out ivec4 vA;flat out vec2 vB;
//! vmain
vA=ivec4(iA+.5);vB=iB;
//! decl
flat in ivec4 vA;flat in vec2 vB;const vec3 SA[8]=vec3[8](vec3(.93,.36,.07),vec3(.02,.30,.33),vec3(.70,.045,.055),vec3(.86,.80,.68),vec3(.09,.075,.30),vec3(.88,.55,.05),vec3(.80,.20,.24),vec3(.03,.42,.38));
      vec3 pick(float h){return h<.36?SA[vA.y]:h<.66?SA[vA.z]:h<.86?SA[vA.w]:SA[3];}
//! surf
float d=length(uCam-vW),x=vUv.x*20.,y=vUv.y;vec2 px=vec2(fwidth(x),fwidth(y));if(px.x>8.)px.x=.01;
    if(y>1.5){s.albedo=y<3.?mix(vec3(.30,.17,.075),vec3(.52,.33,.16),step(.5,fract(floor(vUv.x*16.)*.5+floor(y*18.)*.5)))*(.8+.3*vnoise(vUv*40.)):y<4.?vec3(.30,.29,.28):vec3(.06);if(y>2.75&&y<3.)s.albedo=vec3(.16,.07,.03);s.rough=.8;}
    else{vec3 a=SA[vA.y],b=SA[vA.z],c=SA[vA.w],k;float gi=floor(x),f=px.x*.75+.01;
      if(vA.x==0){float w=mod(gi,4.);k=w<2.?a:w<3.?b:c;}
      else if(vA.x==1){float z=y*9.+abs(fract(x*.25)-.5)*2.6,i=floor(z);k=mod(i,3.)<1.?a:mod(i,3.)<2.?b:c;float e=min(fract(z),1.-fract(z)),w=fwidth(z);k=mix(k,(a+b+c)/3.,smoothstep(.8,3.,w));}
      else if(vA.x==2){k=y<.30?a:y<.36?c:y<.60?b:y<.66?c:y<.86?a:b;}
      else if(vA.x==3){vec2 q=vec2(floor(x*.5),floor(y*8.));float h=hash12(q+vec2(vA.y*7,vA.z*3));k=pick(h);vec2 l=vec2(fract(x*.5),fract(y*8.))-.5;float o=hash12(q+31.);if(o>.70)k=mix(k,pick(fract(h+.37)),step(abs(l.x)+abs(l.y),.34));else if(o>.45)k=mix(k,pick(fract(h+.5)),step(.5,fract(l.x*3.+.25)));}
      else{float r=length(vec2((fract(vUv.x*2.+.25)-.5)*4.4,(y-.56)*4.2)),an=atan(y-.56,(fract(vUv.x*2.+.25)-.5)*1.05);k=mix(a,b,step(r,.62));k=mix(k,b,step(r,1.25)*step(.72,r)*step(.5,fract(an*2.546)));k=y>.90||y<.12?c:k;}
      float sg=min(fract(x),1.-fract(x)),sr=abs(fract(y*16.)-.5),seam=max(smoothstep(.05+f,.01,sg)*min(1.,.07/f),smoothstep(.02+px.y*16.,.0,.5-sr)*.7*min(1.,.03/max(px.y*16.,.03)));
      k*=1.-.32*seam;k*=.93+.12*vnoise(vec2(x*1.3,y*31.));s.albedo=k;s.rough=.72;s.spec=vec3(.025);s.trans=1.15*(1.-.5*seam)*smoothstep(0.,.12,y+.04);
      /* the burner: a few seconds of flame, then a long quiet */
      float t=fract(uTime*.071+vB.x),fl=smoothstep(0.,.015,t)*smoothstep(.17,.13,t)*(.82+.18*sin(uTime*23.+vB.x*40.));s.emissive+=k*vec3(1.,.62,.28)*fl*(.95*exp(-y*3.2)+.18);}
    if(y>3.&&y<4.){float t=fract(uTime*.071+vB.x);s.emissive+=vec3(1.,.5,.16)*smoothstep(0.,.015,t)*smoothstep(.17,.13,t)*14.;}
