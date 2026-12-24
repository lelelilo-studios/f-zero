//! program foliage scene
//! world wet
//! state cull=none blend=one,zero,zero,zero a2c
//! vs
#include "foliage_vs"
//! fs
in vec2 vA,vB,vC2;in vec4 vK;in vec3 vR,vU,vF,vW;flat in float vAo,vHt;flat in vec3 vTint,vTone;uniform sampler2D tC,tN;float mip(vec2 u){vec2 a=dFdx(u*vec2(4096,2048)),b=dFdy(u*vec2(4096,2048));return max(0.,.5*log2(max(dot(a,a),dot(b,b))));}
    vec3 shadeLeaf(Surf s,vec3 P){vec3 V=normalize(uCam-P),N=s.N,L=uSunDir,E=uSunE*s.shadow;float nl=dot(N,L);vec3 c=E*s.albedo/PI*sat(nl*.8+.2);float g=pow(sat(dot(-V,L)),3.);c+=E*s.albedo/PI*vec3(1.,.96,.52)*.82*s.trans*(sat(-nl*.75+.25)*1.4+g*1.5);c+=s.albedo*mix(irradiance(N),irradiance(vec3(0,1,0)),.35)*2.5*s.sky*s.ao;vec3 H=normalize(V+L);c+=E*.035*pow(sat(dot(N,H)),22.)*sat(nl);return c;}
void main(){if(vW.y<uClipY)discard;float m=min(mip(vA),5.);vec4 a=textureLod(tC,vA,max(0.,m-.4)),b=textureLod(tC,vB,max(0.,m-.4));float k=vK.x;vec4 c=mix(a,b,k);float al=c.a,sf=smoothstep(1.6,3.8,m);c.rgb=(a.rgb*a.a*(1.-k)+b.rgb*b.a*k)/max(al,1e-3);// leaves average away with distance; clumps of them do not. A noise in the tree's own metres carries the holes, the ragged rim and the light on each clump
    vec2 cq=vec2(dot(vW,vR),dot(vW,vU));float pw=max(length(dFdx(cq)),length(dFdy(cq))),cm=smoothstep(.7,2.2,m)*(1.-smoothstep(.30,.75,pw));vec2 ld=vec2(dot(uSunDir,vR),dot(uSunDir,vU))+vec2(0.,.55);ld*=.42/max(length(ld),.3);
    float h1=vnoise(cq*1.05+vTint.xy*90.),h2=vnoise(cq*2.7+vTint.zx*90.),h0=h1*.60+h2*.40,g1=vnoise((cq+ld)*1.05+vTint.xy*90.),g2=vnoise((cq+ld)*2.7+vTint.zx*90.),dl=(h0-g1*.60-g2*.40);
    al=sat(al-(.55-h0)*cm*1.35*smoothstep(.06,.34,al)*(1.-smoothstep(.80,1.,al)*.45));al=mix((al*(1.+m*.22)-.42)/max(fwidth(al),.02)+.5,smoothstep(.10,.78,al),sf);if(al<.06)discard;
    vec3 n=mix(texture(tN,vA).rgb,texture(tN,vB).rgb,k);vec2 q=n.xy*2.-1.;vec3 Nl=normalize(vR*q.x+vU*q.y+vF*sqrt(max(.05,1.-dot(q,q))));
    // canopy-scale normal keeps the crown round when leaves drop below a pixel
    vec2 cu=fract(vA*vec2(16,8))*2.-1.;vec3 Nc=normalize(vR*cu.x*.9-vU*(cu.y*.8-.25)+vF*.55);float L=length(uCam-vW);Surf s=newSurf(normalize(mix(Nl,Nc,.35+.4*sat(m/4.))));s.Ng=uSunDir;
    vec3 alb=c.rgb*vec3(.80,.88,.66)*vTint*vTone;float gr=dot(alb,vec3(.3,.5,.2));alb=mix(alb,vec3(gr)*vec3(1.02,1.02,.84),.42);s.albedo=alb*vec3(1.00,1.01,.96)+vec3(.006,.010,.003);s.rough=.72;s.spec=vec3(.028);s.trans=.52*smoothstep(.0,.05,alb.g-alb.b);s.ao=mix(.30,1.,n.b)*mix(.45,1.,vAo)*mix(.55,1.,smoothstep(-1.,.35,-cu.y));s.sky=mix(.5,1.,vAo);float cl=mix(1.,clamp(1.+dl*2.4+(h0-.5)*1.1,.40,1.45),cm);s.ao*=mix(1.,min(cl,1.15),.9);
    vec3 P=vW+uSunDir*(vHt*.62+.6);s.shadow=sunShadow(P,uSunDir)*mix(.58,1.,smoothstep(.15,.75,n.b))*cl;vec3 V0=vW;vec3 col;{float so=uShadowOn;col=shadeLeaf(s,vW);}
    col=applyFog(col,vW);oCol=vec4(min(col,vec3(40.)),uRefl>.5?1.:clamp(al,0.,1.));}

//! program foliage_depth scene
//! world wet
//! state cull=none color_write=0
//! define SHADOW
//! vs
#include "foliage_vs"
//! fs
in vec2 vA,vB,vC2;in vec4 vK;in vec3 vR,vU,vF,vW;flat in float vAo,vHt;flat in vec3 vTint,vTone;uniform sampler2D tC;void main(){float a=mix(textureLod(tC,vA,1.5).a,textureLod(tC,vB,1.5).a,vK.x);if(a<.45)discard;oCol=vec4(1);}
