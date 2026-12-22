#version 300 es
// Cardify visualizer: Glass cells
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

vec2 p=u*5.+vec2(E*.08,0);vec2 ip=floor(p),fp=fract(p);float d1=8.,d2=8.;vec2 id=ip;
for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){vec2 g=vec2(x,y);vec2 o2=h22(ip+g);o2=.5+.42*sin(T*.5+6.2831*o2);
 float d=length(g+o2-fp);if(d<d1){d2=d1;d1=d;id=ip+g;}else if(d<d2)d2=d;}
float e=d2-d1,hs=h21(id),s=spec(hs*.9);
vec3 col=pal(hs*.5+.45,vec3(.5),vec3(.5),vec3(1.),vec3(.0,.1,.2));
c=col*(.1+s*1.3)*smoothstep(0.,.45,e)*(1.-d1*.6)+vec3(.85,.92,1.)*smoothstep(.04,0.,e)*(.25+H*.9);
o=vec4(post(c,f),1.);}
