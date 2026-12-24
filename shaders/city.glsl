//! program city_land lit
//! world wet
//! state cull=none
//! decl
uniform sampler2D tCity,tPlan;uniform vec4 uSq;
//! surf
vec3 P=vW;vec2 q=(P.xz-uSq.xy)*uSq.zw;vec3 pl=texture(tPlan,q).rgb;float sd=(pl.g*255.-128.)*.5;if(sd<0.)discard;
      vec3 c=texture(tCity,q).rgb;float px=max(fwidth(P.x),fwidth(P.z)),nr=smoothstep(3.5,.8,px),a=vnoise(P.xz*.31),b=vnoise(P.xz*.93);float wd=smoothstep(.012,.05,c.g-max(c.r,c.b));/* what is green grows: it has crowns, and gullies between them */
      s.albedo=c*mix(1.,.62+.76*mix(a,b,.5),nr*(.35+.65*wd));s.rough=.92;s.N=normalize(s.N+vec3(a-.5,0.,b-.5)*(.25+.6*wd)*nr);s.ao=1.;s.spec=vec3(.02);s.extra=uSunE*vec3(.95,1.,1.22)*.085*smoothstep(120.,1100.,uCam.y);/* the higher one looks from, the later in the day it is down there: see setAltitude */

//! program city_mask scene
//! world wet
//! state cull=none
//! vs
out vec2 q;uniform vec4 uSq;void main(){q=(position.xz-uSq.xy)*uSq.zw;gl_Position=projectionMatrix*viewMatrix*vec4(position,1);}
//! fs
in vec2 q;uniform sampler2D tPlan;void main(){if(texture(tPlan,q).g<.502)discard;oCol=vec4(1);}
