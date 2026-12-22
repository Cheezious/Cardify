#version 300 es
// Cardify visualizer: Pulse ring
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

void main(){vec2 f=gl_FragCoord.xy,uv=f/R,u=(f-.5*R)/min(R.x,R.y);vec3 c=vec3(0);

float r=length(u),t=atan(u.x,u.y),x=abs(t)/PI;
vec3 tint=pal(T*.015+B*.08,vec3(.55,.5,.65),vec3(.45,.4,.35),vec3(1.),vec3(.0,.18,.4));
float fog=fbm(u*2.2/(1.+B*.2)-normalize(u+1e-4)*E*.06);
c+=vec3(.015,.015,.03)+tint*fog*fog*.22*(.35+L);
float lr=log(max(r,1e-3));
for(int i=0;i<3;i++){float fi=float(i);
 vec2 g=vec2(t/(2.*PI)*(40.+fi*26.),(lr-E*(.2+fi*.08))*(7.+fi*3.));
 vec2 id=floor(g),q=fract(g)-.5,p=(h22(id+fi*17.)-.5)*.6;
 float d=length(q-p),on=step(.6,h21(id+fi*3.1));
 c+=mix(vec3(1.),tint,.35)*smoothstep(.14,.02,d)*on*smoothstep(.22,.5,r)*(.18+fi*.1+K*.5);}
float R0=.19+B*.02+K*.025;
float N=48.,bi=floor(x*N),bx=fract(x*N);
float s=pow(spec((bi+.5)/N*.72),1.15);
float ins=R0+.016,len=.01+s*.19*(1.+K*.25);
float arc=abs(bx-.5)*PI*r/N;
float w=smoothstep(.0052,.003,arc)*step(ins,r);
vec3 bc=mix(tint,vec3(1.),.5+.5*s);
c+=bc*w*step(r,ins+len)*1.25;
c+=bc*w*exp(-max(r-ins-len,0.)*38.)*s*.35;
c+=vec3(1.)*smoothstep(.005,.0,abs(r-R0-.005))*(.6+K*.9);
float ring=fract(E*.3);
c+=tint*exp(-abs(r-R0-ring*.9)*55.)*(1.-ring)*.3*(.3+B);
float disc=smoothstep(R0+.002,R0-.002,r);
c=mix(c,vec3(.025)+tint*.07+tint*exp(-r*9.)*.2*(.5+L),disc);
o=vec4(post(c,f),1.);}
