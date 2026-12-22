#version 300 es
// Cardify visualizer: Glow orb
// Fragment shader. Draw one full-screen triangle; inputs are listed in README.md.
precision highp float;
uniform vec2 R;uniform float T,E,B,M,H,L,K;uniform sampler2D S,P;
out vec4 o;
#define PI 3.14159265
float h21(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
vec2 h22(vec2 p){float n=h21(p);return vec2(n,h21(p+n));}
float n2(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h21(i),h21(i+vec2(1,0)),f.x),mix(h21(i+vec2(0,1)),h21(i+1.),f.x),f.y);}
float fbm(vec2 p){float s=0.,a=.5;for(int i=0;i<5;i++){s+=a*n2(p);p=mat2(1.6,1.2,-1.2,1.6)*p;a*=.5;}return s;}
mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,-s,s,c);}
vec3 pal(float t,vec3 a,vec3 b,vec3 c,vec3 d){return a+b*cos(6.28318*(c*t+d));}
vec3 hue(float t){return .5+.5*cos(6.28318*(t+vec3(0,.33,.67)));}
float spec(float x){return texture(S,vec2(clamp(x,0.,1.),.25)).r;}
float wav(float x){return texture(S,vec2(clamp(x,0.,1.),.75)).r*2.-1.;}
float sdSeg(vec2 p,vec2 a,vec2 b){vec2 pa=p-a,ba=b-a;float h=clamp(dot(pa,ba)/dot(ba,ba),0.,1.);return length(pa-ba*h);}
float smin(float a,float b,float k){float h=clamp(.5+.5*(b-a)/k,0.,1.);return mix(b,a,h)-k*h*(1.-h);}
vec3 post(vec3 c,vec2 f){c=max(c,0.);c=c*1.25/(1.+c*.3);vec2 q=f/R-.5;c*=1.-.45*dot(q,q);c+=(h21(f+fract(T*.37)*311.)-.5)*.03;return c;}

float mapO(vec3 p){vec3 q=p;q.xz*=rot(E*.2);q.xy*=rot(E*.13);
 float d=.07*sin(q.x*3.+T)*sin(q.y*3.+T*1.1)*sin(q.z*3.+T*.7)*(.6+B*2.)+.025*sin(q.x*7.-T*2.)*sin(q.y*6.)*(.3+H*2.);
 return length(p)-(1.+d);}
void main(){vec2 f=gl_FragCoord.xy,uv=f/R,u=(f-.5*R)/R.y;vec3 c=vec3(0);

vec3 ro=vec3(0,0,-3.2),rd=normalize(vec3(u,1.5));float t=0.;vec3 p;bool hit=false;
for(int i=0;i<70;i++){p=ro+rd*t;float d=mapO(p);if(d<.002){hit=true;break;}t+=d*.6;if(t>7.)break;}
float halo=exp(-max(length(u)-.42,0.)*6.);
c=vec3(.25,.15,.55)*halo*(.3+L*.8);
if(hit){vec2 e=vec2(.003,0);
 vec3 nn=normalize(vec3(mapO(p+e.xyy)-mapO(p-e.xyy),mapO(p+e.yxy)-mapO(p-e.yxy),mapO(p+e.yyx)-mapO(p-e.yyx)));
 float fr=pow(1.-max(dot(nn,-rd),0.),3.);
 vec3 base=mix(vec3(.08,.05,.2),hue(.75+nn.y*.15+T*.02),.35);
 c=base*(.4+.6*max(dot(nn,normalize(vec3(.5,.8,-.6))),0.))+mix(vec3(.4,.6,1.),vec3(1.,.4,.8),nn.x*.5+.5)*fr*(1.4+M*1.5);}
o=vec4(post(c,f),1.);}
