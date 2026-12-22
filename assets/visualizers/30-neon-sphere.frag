#version 300 es
// Cardify visualizer: Neon sphere
// Fragment shader. P holds the dots drawn by particles.vert, with mipmaps; the look follows GLSLAudioVisualizer (MIT, see NOTICE.md).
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

void main(){vec2 f=gl_FragCoord.xy,uv=f/R,u=(f-.5*R)/min(R.x,R.y);vec3 c=vec3(0);

float d=dots(uv,0.),near=bloom(uv,1.5),mid=bloom(uv,3.5),far=bloom(uv,5.5);
float sway=clamp(.5+u.y*1.1+.35*sin(T*.25)+(B-.3)*.4,0.,1.);
vec3 ink=mix(vec3(.02,.36,1.),vec3(1.,.02,.16),sway);
ink=mix(ink,vec3(.85,.05,1.),smoothstep(.25,.5,sway)*smoothstep(.75,.5,sway)*.8);
c=ink*(d*1.1+near*.35)+mix(ink,vec3(1.),.6)*smoothstep(.7,1.35,d+near*.25)*.35;
c+=ink*(mid*.55+far*.9)*(.6+K*.7);
o=vec4(post(c,f),1.);}
