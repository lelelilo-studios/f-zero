else if(m==15){int q=vM.y;float n=vnoise(vUv*vec2(3.1,1.3)+par*50.);
  if(q<8){vec3 b=q==0?vec3(.34,.105,.060):q==1?vec3(.065,.20,.235):q==2?vec3(.36,.37,.37):q==3?vec3(.19,.085,.050):vec3(.265,.205,.125);
    if(q<4){float rb=vUv.x*5.2,fw=fwidth(rb),c=mix(.5+.5*cos(rb*6.2832),.5,smoothstep(.35,.9,fw));b*=.70+.42*c;float rs=smoothstep(.50,.78,n*.6+vnoise(vUv*.9+par*9.)*.55);b=mix(b,vec3(.20,.085,.040),rs*.7);b*=1.-.35*smoothstep(.06,.0,abs(fract(vUv.y/2.1)-.02));s.rough=.55;s.metal=.0;s.spec=vec3(.05);}
    else{float st=vnoise(vec2(vUv.x*17.,vUv.y*1.3+par*9.)),lay=fract(vUv.y/.42+vnoise(vec2(vUv.x*2.,3.))*.5);b*=(.62+.65*st)*(.70+.40*lay);b=mix(b,vec3(.20,.19,.17),.35*vnoise(vUv*.7+par*33.));s.rough=.95;}
    s.albedo=b;s.ao=.95;
  }else if(q<16){vec3 b=q==8?vec3(.13,.36,.36):q==9?vec3(.60,.55,.44):q==10?vec3(.52,.24,.17):q==11?vec3(.20,.125,.075):q==12?vec3(.50,.47,.20):vec3(.55,.56,.55);
    float bd=vUv.x*5.5,fw=fwidth(bd);b*=1.-.35*smoothstep(.40,.5,abs(fract(bd)-.5))*(1.-smoothstep(.4,1.,fw));b*=.68+.5*n;b=mix(b,vec3(.17,.135,.10),smoothstep(.62,.85,n*.6+vnoise(vUv*1.1+par*7.)*.5)*.6);
    // shutters and a door, some with somebody home
    vec2 g=vec2(vUv.x/2.3,vUv.y),id=vec2(floor(g.x),par*31.);float h=hash12(id+3.),dr=step(.72,h);vec2 f=vec2(abs(fract(g.x)-.5)*2.3,abs(g.y-(dr>.5?1.02:1.45))),hs=dr>.5?vec2(.44,1.02):vec2(.42,.48);float px=max(fwidth(vUv.x),fwidth(vUv.y))*.8+.01,in0=smoothstep(px,-px,max(f.x-hs.x,f.y-hs.y)),fr=smoothstep(px,-px,max(f.x-hs.x,f.y-hs.y)-.09)-in0;
    b=mix(b,vec3(.60,.58,.52),fr*.7);float lt=step(.42,hash12(id+9.));b=mix(b,vec3(.020,.018,.016),in0);s.emissive=vec3(1.,.58,.24)*in0*lt*.62;s.rough=.8;s.albedo=b;s.ao=mix(.55,1.,smoothstep(2.7,1.9,vUv.y));
  }else{vec3 b=q==16?vec3(.72,.72,.70):q==17?vec3(.10,.26,.42):q==18?vec3(.10,.36,.33):q==19?vec3(.52,.075,.045):q==20?vec3(.60,.36,.06):q==21?vec3(.05,.17,.36):vec3(.62,.60,.55);b*=.80+.30*n;b=mix(b,b*.45,smoothstep(.75,.15,P.y)*.8);s.albedo=b;s.rough=.38;s.coat=.25;s.coatRough=.25;}
}
