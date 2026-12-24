uniform mat4 uRay;out vec3 vD;void main(){gl_Position=vec4(position.xy,.9999999,1);vec4 a=uRay*vec4(position.xy,1,1);vD=a.xyz/a.w;}
