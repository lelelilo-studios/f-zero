// boost pads and charging strips, wherever this circuit has them
uniform float uPadT[32],uRound;uniform vec4 uPads[32],uCharge[8];uniform int uPadN,uChargeN; // uPads: s, u. uRound: once round the tube
struct Plate{float on;vec3 alb;float rough;float metal;vec3 em;};
Plate plates(float S,float u,vec3 P,float px,float d){Plate p=Plate(0.,vec3(0),.3,0.,vec3(0));
  for(int i=0;i<uPadN;i++){vec2 b=vec2(S,u)-uPads[i].xy;if(abs(b.x)>9.)continue;if(abs(b.y)>60.)b.y-=sign(b.y)*uRound;if(abs(b.x)<7.&&abs(b.y)<4.4){
    float ed=min(7.-abs(b.x),4.4-abs(b.y)),hit=uTime-uPadT[i],fl=exp(-hit*3.2)*step(0.,hit),run=exp(-sq((b.x+7.-hit*46.)/1.5))*step(0.,hit)*step(hit,.6);
    // four arrows that chase one another up the pad, white-hot along the spine
    float q=(b.x-abs(b.y)*.80)/3.5-uTime*2.4,ch=fract(q),w=fwidth(q)+uPace*.05,cv=smoothstep(0.,.10+w,ch)*smoothstep(.62+w,.48-w*.5,ch);cv=mix(cv,.5,smoothstep(.4,1.,w));cv*=smoothstep(.45,.75,ed)*smoothstep(4.0,3.6,abs(b.y));float hot=cv*smoothstep(.14,.32,ch)*smoothstep(.52,.36,ch);
    p.on=1.;p.alb=vec3(.030,.018,.030);p.rough=.22;p.em=vec3(1.,.050,.40)*(cv*2.5+bar(ed,.20,.09)*3.6+.10+.05*sin(uTime*7.)+.3*fl+2.6*run)+vec3(1.,.72,.62)*(hot*.95+run*1.2+fl*.1);}
    else{float g=length(max(abs(b)-vec2(7.,4.4),0.));p.em+=vec3(1.,.05,.40)*.20*exp(-g*1.7)*(1.+2.*exp(-(uTime-uPadT[i])*3.)*step(uPadT[i],uTime));}}
  for(int i=0;i<uChargeN;i++){vec4 c=uCharge[i];if(S>c.x-2.&&S<c.y+2.&&u>c.z-3.&&u<c.w+3.){float ed=min(min(S-c.x,c.y-S),min(u-c.z,c.w-u));if(ed<0.){p.em+=vec3(.04,1.,.55)*.10*exp(ed*1.7);continue;}
    vec2 g=vec2(u-c.z,S-c.x);float hwc=(c.w-c.z)*.5,cx=abs(g.x-hwc)/hwc,cell=fract(g.y/1.5),cid=floor(g.y/1.5);float coil=smoothstep(.10+px,.10,abs(cell-.5)-.13)*step(cx,.88);float wnd=.62+.38*sin(cell*62.8);
    float cf=smoothstep(.25,.7,fwidth(g.y/1.5)+uPace*.10*smoothstep(50.,8.,d));p.on=1.;p.alb=mix(vec3(.008,.020,.017),vec3(.30,.17,.08)*wnd,coil*.75);p.rough=mix(.10,.32,coil);p.metal=coil*.8;coil=mix(coil,.26*step(cx,.88),cf);wnd=mix(wnd,.62,cf);
    // long waves of charge roll up the strip; where a craft is drinking, the coils under it flare and arcs crawl in from the rails
    float pul=.22+1.1*pow(.5+.5*sin(g.y*.16-uTime*8.),4.),me=uOn.z*exp(-sq((S-uOn.x-2.)/9.)),ar=0.;for(int k=0;k<2;k++){float fk=float(k),z=(vnoise(vec2(g.y*.55+fk*31.,floor(uTime*10.+fk*.5)*1.7+fk*7.))-.5)*hwc*1.7+(vnoise(vec2(g.y*2.3,floor(uTime*10.+fk*.5)+fk*19.))-.5)*1.1;ar+=exp(-abs(g.x-hwc-z)*(9.-5.*cf))*(.55+.9*hash12(vec2(floor(uTime*31.),fk+2.)))*(1.-.6*fract(uTime*10.+fk*.5));}
    p.em=vec3(.05,1.,.56)*(coil*wnd*1.55*pul+bar(ed,.18,.07)*(3.0+4.*me)+.05*pul+me*(.12+coil*1.5))+vec3(.45,1.,.80)*ar*(.22*pul+5.*me);p.em*=1.-.72*uOn.z*exp(-sq((S-uOn.x+.4)/4.2)-sq((u-uOn.y)/2.9));}}
  p.em*=mix(1.,.52,smoothstep(-2.,-14.,P.y)); // the eye opens up down here, so the lamps are turned down to match
  if(P.y<-2.5)p.em*=exp(min(max(0.,d-110.)*.8,170.)*(vec3(.0230,.0092,.0062)-vec3(.0070)));
  return p;}
