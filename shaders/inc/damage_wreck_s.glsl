{float hot=uCp[ck].w,ch=uCc[ck].w,sd=9.;if(vCk.y>.5){sd=ripAt(p,vPart.z,uCuts[int(vPart.w+.5)]);if((sd<0.)!=(vCk.y<1.5))discard;}float e=abs(sd),n1=n3(p*vec3(6.,6.,4.)),fine=n3(p*27.);
      if(vMat==10){float h=smoothstep(.40,.44,abs(fract((p.x+p.z)*5.5)-.5));s.albedo=mix(vec3(.30,.32,.17),vec3(.52,.50,.47),smoothstep(.35,.6,n1))*(1.-.5*h)*(.35+.5*fine)*mix(.12,1.,smoothstep(.30,.62,n1+.25*(fine-.5)));s.metal=.55;s.rough=.62;s.coat=0.;s.ao=1.;s.emissive=vec3(1.,.20,.03)*hot*hot*.5*smoothstep(.45,.8,n1);}
      else if(vMat==11){float t=vC.a;s.albedo=t<.3?vec3(.015):t<.55?vec3(.75,.20,.02):t<.75?vec3(.60,.33,.17):vec3(.55,.52,.05);s.metal=t>.55&&t<.75?1.:0.;s.rough=.5;s.coat=0.;s.ao=1.;s.emissive=vec3(0);}
      else if(vMat==12){float a=atan(n.y,n.x);s.albedo=heat(sat(.25+.5*n1+.3*sin(p.z*9.)))*(.45+.6*fine);s.metal=1.;s.rough=.36;s.coat=0.;s.ao=.75+.25*sin(p.z*40.);s.emissive=vec3(1.,.24,.035)*hot*hot*1.6*smoothstep(.40,.75,n1+.15*sin(p.z*17.));}
      else{
        // the inside of the skin, then the torn lip: bent bare metal, glowing while it is fresh
        if(!gl_FrontFacing&&(vMat==0||vMat==1)){float h;s.albedo=ribs(p,h);if(vMat==1)s.albedo=vec3(.03)+.05*h;s.metal=.65*float(vMat==0);s.rough=.5;s.coat=0.;s.ao=.65+.35*h;s.emissive=vec3(0);}
        if(vMat==2){float so=smoothstep(.34,.72,n1*.75+fine*.35);s.albedo*=mix(.10,.62,so);s.rough=mix(.75,.46,so);s.metal=mix(.25,1.,so);}
        if(vMat==3){float cr;vec3 id=crush(p*vec3(6.,6.,5.),cr);float l=smoothstep(.05,.0,cr)*step(.30,n1);s.albedo=mix(s.albedo,vec3(.75,.80,.82),l*.8);s.rough=mix(s.rough,.5,l);s.N=normalize(s.N+uRot*id*.10);}
        float b=smoothstep(.30,.02,e+(n1-.5)*.34)*(.35+.65*ch);s.albedo=mix(s.albedo,vec3(.030,.028,.026),b*.92);s.coat*=1.-b;s.rough=mix(s.rough,.8,b);
        float l=smoothstep(.050+.05*n1,.018+.03*n1,e);if(vMat==1)l*=.25;s.albedo=mix(s.albedo,vec3(.62,.60,.56)*(.5+.6*fine),l);s.metal=mix(s.metal,1.,l);s.rough=mix(s.rough,.38,l);
        float so=smoothstep(.70-.62*ch,1.0-.55*ch,n3(p*vec3(2.1,2.1,1.1)+float(ck)*1.7)*.62+n1*.26+fine*.14+.18*smoothstep(.5,.05,e));if(vMat==4||vMat==2)so*=.45;if(vMat!=5){s.albedo*=1.-.90*so*step(.01,ch);s.coat*=1.-so*step(.01,ch);s.rough=mix(s.rough,.85,so*.7*step(.01,ch));}
        float gl=smoothstep(.42,.74,n3(p*vec3(3.1,3.1,2.3)+float(ck))+.25*(hot-.9));s.emissive=s.emissive*(vMat==4?.35*hot:.0)+(vec3(1.,.20,.025)*(3.2*l+1.3*exp(-e*11.))*(.3+1.4*fine)+vec3(1.,.5,.16)*l*hot*hot*2.2)*hot*hot*gl;}}
