{int k=int(aCk.x+.5);vCk=aCk.xy;if(vMat<9||vMat>12){float e=aCk.y<.5?9.:abs(ripAt(pos,aPart.z,uCuts[int(aPart.w+.5)])),b=exp(-e*3.2);pos+=nor*((n3(pos*4.1+float(k))-.45)*.42*b+(n3(pos*2.2+float(k)*3.)-.5)*.13);}
  vec3 r=qrot(uCq[k],pos-uCc[k].xyz)*0.64;w=vec4(uCp[k].xyz+r,1.);vN=qrot(uCq[k],normalize(nor));if(uCp[k].w<.01)w=vec4(0.,-900.,0.,1.);}
