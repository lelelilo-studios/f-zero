//! program wreck_depth scene
//! state cull=none color_write=0
//! vs
#include "wreck_vt"
void main(){int k=int(aCk.x+.5);vec3 r=qrot(uCq[k],position-uCc[k].xyz)*0.64;gl_Position=projectionMatrix*viewMatrix*vec4(uCp[k].xyz+r*step(.01,uCp[k].w),1.);}
//! fs
void main(){oCol=vec4(1);}
