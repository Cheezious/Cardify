#version 300 es
// Cardify visualizer: Spectrum trails
// Fragment shader. Draw one full-screen triangle; the look follows yue (MIT, see NOTICE.md).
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
float peak(float x){return pow((spec(x-.012)+spec(x)*2.+spec(x+.012))*.25,1.2);}

void main(){vec2 f=gl_FragCoord.xy,uv=f/R,u=(f-.5*R)/min(R.x,R.y);vec3 c=vec3(0);

vec2 q=u-vec2(sin(T*.3),cos(T*.39))*.009;
float r=length(q),a=atan(q.x,q.y)/(2.*PI)+.5,R0=.19+B*.016+K*.03;
vec3 ink=mix(vec3(.1,.62,1.),vec3(.72,.3,1.),.5+.5*sin(T*.07));
float mist=fbm(u*2.4+vec2(E*.04,0.));
c+=ink*mist*mist*.3*(.4+L)+vec3(.008,.008,.014);
float n=120.;
for(int k=-1;k<=1;k++){float id=floor(a*n)+float(k),h=abs((id+.5)/n*2.-1.);
 float s=peak((1.-h)*.72)*(1.+(1.-h)*.35),tall=s*.21*(1.+K*.15),an=((id+.5)/n-.5)*2.*PI;
 vec2 way=vec2(sin(an),cos(an));float base=R0+.016;
 float many=floor(clamp(tall*48.,0.,6.));
 for(int i=1;i<=6;i++){float fi=float(i);if(fi>many)break;
  float d=length(q-way*(base+tall*fi/(many+1.)));
  c+=ink*smoothstep(.0036+s*.0024,.0014,d)*(.65+s*.5);}
 float d=length(q-way*(base+tall)),z=.0036+s*.0062;
 c+=mix(ink,vec3(1.),.35+s*.4)*smoothstep(z,z*.6,d)*(.6+s*.5);
 c+=ink*exp(-d*70.)*s*.3;}
float edge=R0*.1;
c+=ink*exp(-max(r-R0,0.)*32.)*step(R0-edge,r)*(.28+K*.4);
float rim=smoothstep(R0-edge-.0015,R0-edge+.0015,r)*smoothstep(R0+.0015,R0-.0015,r);
c=mix(c,ink*(.95+K*.4),rim);
c=mix(c,vec3(.015)+ink*.05,smoothstep(R0-edge+.001,R0-edge-.001,r));
o=vec4(post(c,f),1.);}
