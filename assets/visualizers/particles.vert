#version 300 es
// Cardify visualizers: the dots of Particle sphere, Flow sphere and Neon sphere
// Vertex shader. Draw N*N points with additive blending; each point is one dot of a sheet that noise folds and a sphere holds.
// Flow sphere's centre push and soft shell follow NCS4JS, Neon sphere's bass-gated displacement and sparkle follow GLSLAudioVisualizer (both MIT, see NOTICE.md).
precision highp float;
precision highp int;
uniform vec2 R;uniform float T,L,W,F,Z;uniform int N,V;
out float lit;

vec3 grad(ivec3 i){
 uvec3 v=uvec3(i+ivec3(32768))*1664525u+1013904223u;
 v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;v^=v>>16u;
 v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;
 return vec3(v>>8u)/8388608.-1.;
}
float noise(vec3 p){
 ivec3 i=ivec3(floor(p));vec3 f=fract(p),s=f*f*f*(f*(f*6.-15.)+10.);
 float n[8];
 for(int k=0;k<8;k++){ivec3 o=ivec3(k&1,(k>>1)&1,(k>>2)&1);n[k]=dot(grad(i+o),f-vec3(o));}
 return mix(mix(mix(n[0],n[1],s.x),mix(n[2],n[3],s.x),s.y),mix(mix(n[4],n[5],s.x),mix(n[6],n[7],s.x),s.y),s.z);
}
float folds(vec3 p,float fine){return noise(p)+fine*noise(p*1.9+11.);}

void main(){
 vec2 g=(vec2(gl_VertexID%N,gl_VertexID/N)+.5)/float(N),s=g*2.-1.;
 vec3 p;float ball,feather,dot_,shine=1.;
 if(V==0){
  vec3 at=vec3(s*1.05,F*.42);
  vec3 n=vec3(folds(at,.22),folds(at+vec3(17.,3.,5.),.22),folds(at+vec3(5.,29.,11.),.22));
  p=vec3(s*.5,0.)+n*vec3(.62,.62,.34)*(.75+W*.55);
  ball=.66+W*.17;feather=.2+W*.07;dot_=1.;
 }else if(V==1){
  float n=folds(vec3(g*4.,F),.5)*.42;
  p=vec3(s*.45+n,(n+.144)*W*.4+.004);
  p.xy*=1.+.45*max(0.,1.-length(p.xy)/.8);
  ball=.6+W*.24;feather=(W+3.)*(W+3.)*.0287;dot_=1.15;
 }else{
  vec3 at=vec3(s*1.9,F*.3);float gate=.25+.75*W;
  vec3 n=vec3(noise(at),noise(at.yzx+7.),noise(at.zxy+19.));
  p=vec3(s*sqrt(1.-s.yx*s.yx*.5)*.56,0.)+n*vec3(.62,.55,.75)*gate*(.5+L*1.6);
  ball=.52+W*.2;feather=ball*.5;
  float spark=noise(vec3(g*60.,T*1.6))+.5;dot_=1.05+spark*spark*(.5+L*1.6);shine=.3+spark*.45;
 }
 float d=length(p),held=1.-clamp((min(d,ball)-(ball-feather))/feather,0.,1.),over=V==0?.4:V==1?.0:.12;
 vec3 q=p/max(d,1e-4)*(d<ball?mix(d,ball,held):ball+(d-ball)*over);
 if(V==2)q.xy*=1.6/(1.6-q.z*.55);
 q.xy*=Z;
 float across=min(R.x,R.y),size=dot_*across*1.05/float(N),shown=max(size,1.);
 lit=shine*min(1.,size*size/(shown*shown))*smoothstep(-.05,.45,length(q.xy)/max(Z,.01)+.12);
 gl_Position=vec4(q.xy*vec2(across/R.x,across/R.y),0.,1.);
 gl_PointSize=shown;
}
