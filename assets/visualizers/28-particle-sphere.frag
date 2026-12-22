#version 300 es
// Cardify visualizer: Particle sphere
// Fragment shader. P holds the dots drawn by particles.vert, with mipmaps; inputs are listed in README.md.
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
float dots(vec2 q,float l){return textureLod(P,q,l).r;}
float bloom(vec2 q,float l){vec2 s=exp2(l)*.75/R;return (dots(q+s,l)+dots(q-s,l)+dots(q+vec2(s.x,-s.y),l)+dots(q+vec2(-s.x,s.y),l))*.25;}

void main(){vec2 f=gl_FragCoord.xy,uv=f/R;vec3 c=vec3(0);

float d=dots(uv,0.),near=bloom(uv,1.5),mid=bloom(uv,3.),far=bloom(uv,5.);
float v=d*.75+near*.45;
c=mix(vec3(.0,.1,.62),vec3(.02,.42,1.),smoothstep(.03,.35,v))*smoothstep(0.,.25,v)*.9;
c=mix(c,vec3(.12,.88,1.),smoothstep(.3,.95,v));
c+=vec3(.55,.9,1.)*smoothstep(.85,1.5,v)*.5;
c+=vec3(.0,.22,.9)*(mid*.55+far*.8)*(.8+K*.5);
c+=vec3(.002,.004,.012);
o=vec4(post(c,f),1.);}
