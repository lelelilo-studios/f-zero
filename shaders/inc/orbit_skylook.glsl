uniform sampler2D tTr,tSV;
vec3 trans(float r,float mu){return texture(tTr,trUV(r,mu)*vec2(255./256.,63./64.)+vec2(.5/256.,.5/64.)).rgb;}
/* how far below level the horizon lies */
float dipAt(float H){return asin(min(1.,sqrt(H*(2.*RP+H))/(RP+H)));}
vec3 airLight(vec3 d){float H=max(uOrb.x,.02),dip=dipAt(H),el=asin(clamp(d.y,-1.,1.)),x=el+dip,v=x>0.?.5+.5*max(sqrt(x/(1.5708+dip)),1./128.):.5-.5*max(sqrt(-x/(1.5708-dip)),1./128.);vec2 h=d.xz/max(length(d.xz),1e-5),s=normalize(uSunDir.xz);float c=clamp(dot(h,s),-1.,1.),u=sqrt(acos(c)/PI);vec3 a=texture(tSV,vec2(u*(127./128.)+.5/128.,v)).rgb;/* away from the sun the low air is white, not straw: what the many turns of the light in it add, that the table leaves out */float w=smoothstep(.55,1.05,a.r/max(a.b,1e-5))*smoothstep(1.5,8.,H)*(1.-.8*pow(sat(c),5.));return mix(a,dot(a,vec3(.25,.6,.15))*vec3(.90,1.,1.12),w);}
