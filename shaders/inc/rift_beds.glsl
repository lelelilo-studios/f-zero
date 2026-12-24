float dip(vec2 p){float q=(p.x*.42+p.y*.91)/390.+.13*sin(p.x*.0041+p.y*.0017),i=floor(q),t=min((q-i)*110.,1.);return 6.*sin(p.x*.0021+1.3)+5.*sin(p.y*.0027+.4)+4.*sin((p.x+p.y)*.0013+2.)+.004*p.x-4.+6.5*mix(sin((i-1.)*2.4),sin(i*2.4),t);}
vec4 bed(float h,float w){float x=(h+60.)/700.5;return textureGrad(tBeds,vec2(x,.5),vec2(w/700.5,0.),vec2(0.));}
