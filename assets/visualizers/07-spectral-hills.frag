#version 300 es
// Cardify visualizer: Spectral hills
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

void main(){vec2 f=gl_FragCoord.xy,uv=f/R,u=(f-.5*R)/R.y;vec3 c=vec3(0);

c=mix(vec3(.03,.02,.08),vec3(.12,.05,.2),uv.y);
for(int i=0;i<9;i++){float fi=float(i);
 float yb=-.45+fi*.085;
 float h=.05+.16*fbm(vec2(u.x*(1.2+fi*.15)+fi*7.+E*.05*(1.+fi*.2),fi))+spec(fi/9.*.8)*.13*exp(-u.x*u.x*3.)*(.6+.4*sin(u.x*4.+E+fi));
 float d=u.y-(yb+h);
 vec3 col=pal(fi/9.*.6+.55+T*.01,vec3(.5),vec3(.5),vec3(1.),vec3(.0,.15,.35));
 if(d<0.){c=col*(.35+.5*exp(d*8.))*(1.-fi*.06);c+=col*exp(d*120.)*(.6+H*.8);break;}
 c+=col*exp(-d*40.)*.08;}
o=vec4(post(c,f),1.);}
