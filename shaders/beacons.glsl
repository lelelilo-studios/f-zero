//! program beacon scene
//! world wet
//! state cull=none transparent blend=one,one,zero,one depth_write=0
//! vs
in vec4 aA,aB;uniform float uPadT[32];uniform vec4 uOn;out vec4 vA,vB;out float vH,vD;void main(){vA=aA;vB=aB;vH=0.;if(aB.x<.5){float h=uTime-uPadT[int(aB.y+.5)];vH=h>0.?exp(-h*2.6):0.;}else vH=uOn.z*exp(-pow((aB.z-uOn.x-3.)/16.,2.));vec4 p=vec4(position,1.);vD=length(uCam-position);gl_Position=projectionMatrix*viewMatrix*p;}
//! fs
in vec4 vA,vB;in float vH,vD;uniform float uPace;void main(){float x=vA.x,y=vA.y/vA.w,end=min(x,vA.z-x);vec3 c;float near=smoothstep(2.,9.,vD),far=1./(1.+vD*.006);
      if(vB.x<.5){float q=(x-abs(y-.42)*2.2)/3.5-uTime*2.4,ch=fract(q),w=fwidth(q)+uPace*.06,cv=smoothstep(0.,.08+w,ch)*smoothstep(.55+w,.42-w*.5,ch);cv=mix(cv,.45,smoothstep(.4,1.,w));float fade=pow(max(0.,1.-y),1.5-vH)*smoothstep(0.,.8,end),foot=exp(-y*16.);
        c=vec3(1.,.045,.38)*(cv*(.75+1.6*vH)+.10+.35*vH)*fade+vec3(1.,.35,.60)*foot*(1.1+3.*vH)*smoothstep(0.,.3,end);}
      else{float s=vB.z,wv=pow(.5+.5*sin(s*.16-uTime*8.),4.),fade=pow(max(0.,1.-y),1.7)*smoothstep(0.,3.,end),foot=exp(-y*14.);
        // beads of charge climbing the curtain
        vec2 g=vec2(s*1.1,y*3.2-uTime*(.9+.5*hash12(vec2(floor(s*1.1),3.))));vec2 id=floor(g),f=fract(g)-.5;float px=fwidth(s)*1.1+uPace*.5,b=smoothstep(.16+px*.6,.04,abs(f.x))*smoothstep(.5,.1,abs(f.y))*step(.62,hash12(id))/(1.+px*4.);
        c=vec3(.03,1.,.50)*((.07+.42*wv+1.5*vH)*fade+b*(1.6+5.*vH)*(1.-y))+vec3(.30,1.,.72)*foot*(.55+1.1*wv+3.*vH);}
      oCol=vec4(c*near*far,0.);}
